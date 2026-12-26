#!/usr/bin/env bash
# Servidores vacíos para `cargo test -p bases -p docker -- --ignored`. Solo escuchan en este equipo.
# «quitar» los borra.
set -euo pipefail

nombres=(malacate-prueba-pg malacate-prueba-mysql malacate-prueba-mariadb malacate-prueba-dynamo)
docker rm --force "${nombres[@]}" >/dev/null 2>&1 || true
[ "${1:-}" = quitar ] && exit 0

clave=clave-de-prueba
docker run -d --name malacate-prueba-pg -e POSTGRES_PASSWORD=$clave -p 127.0.0.1:55432:5432 postgres:17-alpine >/dev/null
docker run -d --name malacate-prueba-mysql -e MYSQL_ROOT_PASSWORD=$clave -e MYSQL_DATABASE=tienda -p 127.0.0.1:53306:3306 mysql:8.4 >/dev/null
docker run -d --name malacate-prueba-mariadb -e MARIADB_ROOT_PASSWORD=$clave -e MARIADB_DATABASE=tienda -p 127.0.0.1:53307:3306 mariadb:11 >/dev/null
docker run -d --name malacate-prueba-dynamo -p 127.0.0.1:58000:8000 amazon/dynamodb-local:3.1.0 >/dev/null

esperar() {
  for _ in $(seq 60); do "$@" >/dev/null 2>&1 && return 0; sleep 1; done
  echo "No abrió: $*" >&2
  exit 1
}
esperar docker exec malacate-prueba-pg pg_isready -h 127.0.0.1 -U postgres
esperar docker exec malacate-prueba-mysql mysql -h 127.0.0.1 -uroot -p$clave -e 'SELECT 1' tienda
esperar docker exec malacate-prueba-mariadb mariadb -h 127.0.0.1 -uroot -p$clave -e 'SELECT 1' tienda

# Claves inventadas: esa DynamoDB acepta cualquiera.
export AWS_ACCESS_KEY_ID=local AWS_SECRET_ACCESS_KEY=local AWS_DEFAULT_REGION=us-east-1 AWS_PAGER=
esperar aws dynamodb list-tables --endpoint-url http://127.0.0.1:58000
aws dynamodb create-table --endpoint-url http://127.0.0.1:58000 --table-name Vuelos \
  --attribute-definitions AttributeName=ruta,AttributeType=S AttributeName=hora,AttributeType=N \
  --key-schema AttributeName=ruta,KeyType=HASH AttributeName=hora,KeyType=RANGE \
  --billing-mode PAY_PER_REQUEST >/dev/null
echo "Listos."
