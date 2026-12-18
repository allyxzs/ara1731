.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1731 demo
serve: build
	./bin/ara1731 serve
grafico: build
	./bin/ara1731 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1731 grafico /tmp/ara1731-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1731-grafico-check.svg
	./bin/ara1731 demo > /dev/null
	./bin/ara1731 board exemplo/futsal.json > /dev/null
clean:
	cargo clean
