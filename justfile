up:
	docker compose -f testenv.docker-compose.yml up --build -d
down:
	docker compose -f testenv.docker-compose.yml down
logs *which:
	docker compose -f testenv.docker-compose.yml logs {{which}}
shell which:
	docker compose -f testenv.docker-compose.yml exec -it {{which}} ash
