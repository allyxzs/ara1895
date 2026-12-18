.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1895 demo
serve: build
	./bin/ara1895 serve
grafico: build
	./bin/ara1895 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1895 grafico /tmp/ara1895-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1895-grafico-check.svg
	./bin/ara1895 demo > /dev/null
	./bin/ara1895 plan exemplo/farms.json > /dev/null
clean:
	cargo clean
