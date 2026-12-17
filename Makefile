.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1227 demo
serve: build
	./bin/ara1227 serve
grafico: build
	./bin/ara1227 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1227 grafico /tmp/ara1227-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1227-grafico-check.svg
	./bin/ara1227 demo > /dev/null
	./bin/ara1227 panel exemplo/linhas.json > /dev/null
clean:
	cargo clean
