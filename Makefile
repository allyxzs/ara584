# ARA 584 — Portaria & Recepção
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara584 demo

serve: build
	./bin/ara584 serve

grafico: build
	./bin/ara584 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara584 grafico /tmp/grafico-584.svg
	diff assets/grafico.svg /tmp/grafico-584.svg
	./bin/ara584 demo > /dev/null

clean:
	cargo clean
