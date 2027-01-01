# Copyright 2016-2026 Andrew Medworth (github@medworth.org.uk)
#
# SPDX-License-Identifier: Apache-2.0

# All generated files go in this directory
build := build

figure_scripts := $(wildcard fig_*.py)
generated_figpdfs := $(patsubst %.py,$(build)/%.pdf,$(figure_scripts))

.PHONY: all $(build)/vc.tex clean lint

all: $(build)/dotsandboxes.pdf

$(build)/dotsandboxes.pdf: dotsandboxes.tex $(generated_figpdfs) $(build)/vc.tex genpdf.py
	./genpdf.py $(build)

$(build)/fig_%.pdf: $(build)/fig_%.svg
	inkscape -D --export-type=pdf --export-latex --export-filename=$@ $<

$(build)/fig_%.svg: fig_%.py svg.py | $(build)
	python3 -B $< > $@

# vc always writes vc.tex in the current directory
$(build)/vc.tex: | $(build)
	bash vc -m
	mv vc.tex $@

$(build):
	mkdir -p $@

lint:
	uv run --locked ruff check .

clean:
	-rm -rf $(build) __pycache__
