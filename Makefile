.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1823 demo
grafico: build
	./bin/ara1823 grafico assets/grafico.svg
serve: build
	./bin/ara1823 serve
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1823 grafico /tmp/ara1823-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1823-grafico-check.svg
	./bin/ara1823 demo > /dev/null
	./bin/ara1823 plan exemplo/travessias.json > /dev/null
clean:
	cargo clean
