# MySQL Fixtures

This tool records MySQL collation behavior into JSONL fixtures. The compose
file defines one service per tested version: `mysql57` (port 3357), `mysql80`
(3380), `mysql84` (3384) and `mysql9` (3390, the latest 9.x release).

MySQL is only needed when regenerating fixtures. The regular Rust test suite
should read the generated fixture files and should not start MySQL.

## Start MySQL

```sh
docker compose -f tools/mysql-fixtures/docker-compose.yml up -d
```

## Generate fixtures

```sh
python3 tools/mysql-fixtures/generate.py \
  --mysql-version 8.4 \
  --port 3384 \
  --case-set uca-sequences \
  --allkeys /path/to/allkeys-4.0.0.txt \
  --allkeys /path/to/allkeys-9.0.0.txt \
  --out-dir fixtures/mysql/8.4
```

If the host does not have a `mysql` client, use the client inside the container
by adding:

```sh
  --mysql-command 'docker compose -f tools/mysql-fixtures/docker-compose.yml exec -T mysql84 mysql -uroot -ppassword --protocol=tcp --default-character-set=utf8mb4 --batch --raw --skip-column-names'
```

Repeat for each version with its service, port and output directory
(`fixtures/mysql/<version>`). MySQL 5.7 has no `utf8mb4_0900_ai_ci`; pass
`--collation` for the other three.

The generator writes separate `*.weights.jsonl` and `*.pairs.jsonl` files for
each requested collation (all supported collations by default).

## Case sets

- `smoke`: small representative corpus.
- `expansions`: smoke plus curated multi-character expansion cases.
- `uca-sequences`: expansions plus contraction-sequence probes from each
  `--allkeys` file.
- `full-chars`: expansions plus every valid Unicode scalar value as a
  single-character string.

The checked-in fixtures use `uca-sequences` with UCA 4.0.0 and 9.0.0 allkeys.

## Full single-character sweep

```sh
python3 tools/mysql-fixtures/generate.py \
  --mysql-version 8.4 \
  --port 3384 \
  --case-set full-chars \
  --out-dir /tmp/mysql-collations-full
```

Full sweeps are not checked in because each weights file is roughly 176 MB.
Run the ignored Rust tests against each version's sweep:

```sh
MYSQL_COLLATIONS_FULL_FIXTURE_ROOT=/tmp/mysql-collations-full \
cargo test --release --test full_fixtures -- --ignored
```

## Compare fixture directories

```sh
python3 tools/mysql-fixtures/diff.py fixtures/mysql/8.4 /tmp/regenerated
```

The diff ignores `mysql_version` labels and compares observed behavior.
