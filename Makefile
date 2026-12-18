.PHONY: build test demo grafico serve assets check clean
build:
	./bin/ara1671 --version
test:
	cargo test
demo:
	./bin/ara1671 demo
grafico:
	./bin/ara1671 grafico assets/grafico.svg
serve:
	./bin/ara1671 serve
assets:
	python3 tools/make_assets.py
check: test
	./bin/ara1671 grafico .grafico-check.svg
	diff assets/grafico.svg .grafico-check.svg
	rm -f .grafico-check.svg
	./bin/ara1671 demo > /dev/null
	./bin/ara1671 analyze exemplo/items.json > /dev/null
clean:
	cargo clean
