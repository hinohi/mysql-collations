# MySQL Fixtures

This tool records MySQL collation behavior into JSONL fixtures.

MySQL is only needed when regenerating fixtures. The regular Rust test suite
should read the generated fixture files and should not start MySQL.

## Start MySQL

```sh
docker compose -f tools/mysql-fixtures/docker-compose.yml up -d mysql80
```

For MySQL 5.7:

```sh
docker compose -f tools/mysql-fixtures/docker-compose.yml up -d mysql57
```

## Generate smoke fixtures

Using the MySQL 8.0 container port:

```sh
python3 tools/mysql-fixtures/generate.py \
  --mysql-version 8.0 \
  --port 3380 \
  --case-set smoke \
  --out-dir fixtures/mysql/8.0
```

If the host does not have a `mysql` client, use the client inside the container:

```sh
python3 tools/mysql-fixtures/generate.py \
  --mysql-version 8.0 \
  --port 3380 \
  --case-set smoke \
  --out-dir fixtures/mysql/8.0 \
  --mysql-command 'docker compose -f tools/mysql-fixtures/docker-compose.yml exec -T mysql80 mysql -uroot -ppassword --protocol=tcp --default-character-set=utf8mb4 --batch --raw --skip-column-names'
```

Using the MySQL 5.7 container port:

```sh
python3 tools/mysql-fixtures/generate.py \
  --mysql-version 5.7 \
  --port 3357 \
  --case-set smoke \
  --out-dir fixtures/mysql/5.7
```

For the MySQL 5.7 container client:

```sh
python3 tools/mysql-fixtures/generate.py \
  --mysql-version 5.7 \
  --port 3357 \
  --case-set smoke \
  --out-dir fixtures/mysql/5.7 \
  --mysql-command 'docker compose -f tools/mysql-fixtures/docker-compose.yml exec -T mysql57 mysql -uroot -ppassword --protocol=tcp --default-character-set=utf8mb4 --batch --raw --skip-column-names'
```

The generator writes separate `*.weights.jsonl` and `*.pairs.jsonl` files for
each requested collation.

## Case sets

- `smoke`: small representative corpus.
- `expansions`: smoke plus curated multi-character expansion cases.
- `uca-sequences`: expansions plus UCA 4.0.0 contraction-sequence probes.
- `full-chars`: expansions plus every valid Unicode scalar value as a
  single-character string.

`uca-sequences` requires `--allkeys /path/to/allkeys-4.0.0.txt`.

## Full single-character sweep

```sh
python3 tools/mysql-fixtures/generate.py \
  --mysql-version 8.0 \
  --port 3380 \
  --case-set full-chars \
  --out-dir fixtures/mysql/8.0
```

The full sweep records every valid Unicode scalar value as a one-character
string. Multi-character expansion cases still come from the curated corpus.

Full sweeps are intentionally not checked in by default because each
collation/version weights file is roughly 176 MB. Generate them under
`/private/tmp` and run the ignored Rust test:

```sh
MYSQL_COLLATIONS_FULL_FIXTURE_ROOT=/private/tmp/mysql-collations-full \
MYSQL_COLLATIONS_FULL_BIN_FIXTURE_ROOT=/private/tmp/mysql-collations-full-bin \
cargo test --test full_fixtures -- --ignored
```

## Compare versions

```sh
python3 tools/mysql-fixtures/diff.py fixtures/mysql/5.7 fixtures/mysql/8.0
```

The diff ignores `mysql_version` labels and compares observed behavior.
