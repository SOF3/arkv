FROM rust:1.101-alpine3.25 AS build

RUN apk add --no-cache jq
ARG PROTOC_VERSION='37.1'
RUN arch=$(uname -m) && \
	url="https://github.com/protocolbuffers/protobuf/releases/download/v${PROTOC_VERSION}/protoc-${PROTOC_VERSION}-linux-${arch}.zip" && \
	wget -O /tmp/protobuf.zip $url && \
	unzip /tmp/protobuf.zip -d /tmp/protobuf && \
	chmod +x /tmp/protobuf/bin/protoc && \
	ln -s /tmp/protobuf/bin/protoc /usr/local/bin/protoc

ENV CARGO_HOME=/var/cache/cargo
WORKDIR /app
ADD Cargo.toml Cargo.toml
ADD Cargo.lock Cargo.lock
ADD packages packages
ADD proto proto

ARG RELEASE_FLAG=''

RUN --mount=type=cache,target=/var/cache/cargo \
	cargo fetch --locked
RUN --mount=type=cache,target=/var/cache/cargo \
	--mount=type=cache,target=/app/target \
	cargo build --offline --locked --all ${RELEASE_FLAG} -F tls-aws-lc \
	--message-format json >/tmp/cargo-messages.json
RUN --mount=type=cache,target=/app/target \
	</tmp/cargo-messages.json jq -r \
	'select(.reason == "compiler-artifact" and .executable).executable | \
	"cp \(.) /usr/local/bin/"' | sh

FROM cfssl/cfssl AS certs
RUN apt-get update && apt-get install -y jq
RUN jq -n '{signing: {default: {expiry: "8760h"}, \
	profiles: { \
		server: {expiry: "8760h", \
			usages: ["signing", "key encipherment", "server auth"], \
		}, \
		client: {expiry: "8760h", \
			usages: ["signing", "key encipherment", "client auth"], \
		}, \
	}}}' >/tmp/config.json
RUN for group in coordinator proxy worker; do \
	for which in server client; do \
		mkdir -p /etc/certs/${group}/${which} && \
		jq -n '{CN: "arkv testenv", key: {algo: "ecdsa", size: 256}}' | \
			cfssl genkey -initca - | \
			cfssljson -bare /etc/certs/${group}/${which}/ca; \
		jq -n --arg group $group '{CN: $group, hosts: [$group, "localhost"], key: {algo: "ecdsa", size: 256}}' | \
			cfssl gencert \
				-ca=/etc/certs/${group}/${which}/ca.pem \
				-ca-key=/etc/certs/${group}/${which}/ca-key.pem \
				-config=/tmp/config.json \
				-profile=$which \
				- | \
			cfssljson -bare /etc/certs/${group}/${which}/${which}; \
		done; \
	done

FROM alpine:3.25 AS coordinator
COPY --from=build /usr/local/bin/arkv-coordinator /usr/local/bin/arkv-coordinator
COPY --from=certs --parents \
	/etc/certs/coordinator/server/server.pem \
	/etc/certs/coordinator/server/server-key.pem \
	/etc/certs/coordinator/client/ca.pem \
	/
ENTRYPOINT ["/usr/local/bin/arkv-coordinator"]

FROM alpine:3.25 AS proxy
COPY --from=build /usr/local/bin/arkv-proxy /usr/local/bin/arkv-proxy
COPY --from=certs --parents \
	/etc/certs/proxy/server/server.pem \
	/etc/certs/proxy/server/server-key.pem \
	/etc/certs/proxy/client/ca.pem \
	/etc/certs/coordinator/server/ca.pem \
	/etc/certs/coordinator/client/client.pem \
	/etc/certs/coordinator/client/client-key.pem \
	/etc/certs/worker/server/ca.pem \
	/etc/certs/worker/client/client.pem \
	/etc/certs/worker/client/client-key.pem \
	/
ENTRYPOINT ["/usr/local/bin/arkv-proxy"]

FROM alpine:3.25 AS worker
COPY --from=build /usr/local/bin/arkv-worker /usr/local/bin/arkv-worker
COPY --from=certs --parents \
	/etc/certs/worker/server/server.pem \
	/etc/certs/worker/server/server-key.pem \
	/etc/certs/worker/client/ca.pem \
	/etc/certs/coordinator/server/ca.pem \
	/etc/certs/coordinator/client/client.pem \
	/etc/certs/coordinator/client/client-key.pem \
	/etc/certs/worker/server/ca.pem \
	/etc/certs/worker/client/client.pem \
	/etc/certs/worker/client/client-key.pem \
	/
ENTRYPOINT ["/usr/local/bin/arkv-worker"]
