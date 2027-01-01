# Dots-and-boxes

This repository is dedicated to [the dots-and-boxes
game](https://en.wikipedia.org/wiki/Dots_and_Boxes). Its website is
[amdw.github.io/dotsandboxes](https://amdw.github.io/dotsandboxes/).

The main thing here is a draft of a paper I am writing on the game. A
PDF version of this paper, built from the head of this repository, is
available
[here](https://amdw.github.io/dotsandboxes/dotsandboxes.pdf) (the
commit used to generate the PDF may be found in the footnote at the
end).

There is also an engine for the game, written in the [Rust programming
language](https://www.rust-lang.org/), which you can use in your
browser at
[amdw.github.io/dotsandboxes/engine](https://amdw.github.io/dotsandboxes/engine/),
with nothing to install. There you can:

* Play dots-and-boxes or strings-and-coins (switching between the two
  views at any time), against the engine or by yourself, or watch the
  engine play a position out
* Start from an empty board of any size, several boards at once (a
  compound position), a named example from Berlekamp's book or the
  paper, a position file, or any position reached in another game
* See the value of every move, either for the rest of the game or
  counting the score so far, and from the point of view of the player
  to move or of A; and the Nimstring value of every move and of each
  part of the position
* Split a position into its independent components, and play any of
  them on its own
* Highlight and play canonical moves (captures which can be made
  without loss)
* See the last move made, optionally marked "?" if it wasn't the best
  move or "??" if it changed the outcome
* Step back and play a different move to try another line. Switch
  between lines below the board to compare the first move where they
  differ
* Share the selected line as a link (the address bar always holds
  one), including which move is shown. Other lines are lost on reload.
  A `.pos` file saves just the position shown

I would be very grateful to learn of any errors in any of this
material.

# Building the paper

## On Linux

To build the PDF from the source in this repository, you need
[LaTeX](http://latex-project.org/), Python 3 and Inkscape (1.0 or
later) to generate the diagrams, `gawk` and Git for the version
footnote, and `make` to coordinate the build. E.g. on Debian or
Ubuntu, `apt-get install --no-install-recommends texlive-latex-base
texlive-fonts-recommended inkscape gawk python3 make git`, `cd` into
this repository, and run `make`. The PDF and all intermediate files
are written to the `build` directory.

To check the Python scripts with [Ruff](https://docs.astral.sh/ruff/),
run `make lint` (requires [uv](https://docs.astral.sh/uv/), which
installs the version of Ruff locked in `uv.lock`).

## Using Docker

Docker helps achieve a reproducible build procedure which works
uniformly from any platform with Docker client support (e.g. Linux,
Mac or Windows) and which doesn't require you to install any packages
(besides Docker itself) on your host system.

First you will need [Docker](https://docker.com/) installed and
working: I would highly recommend you work through the tutorial for
your platform and run some examples to build some basic familiarity
with Docker on your computer before attempting this.

The basic procedure is:

* Build a base image containing the required external packages (which
is slow, as it requires many packages to be downloaded, but you
only have to do it once)
* Perform the build in a container starting from that base image
* Extract any files you may want from that container.

To do this, run the following commands from the root of this repo.
(There may be some slight differences between platforms, e.g. on Linux
you may need to ```sudo``` in order to access the Docker daemon on the
local host - hence the above advice to get some basic familiarity with
Docker on your system first.)

* ```docker build -t dabbase -f docker/Dockerfile.base docker```
* ```docker build -t dabbuild -f docker/Dockerfile.build .```
* ```docker run --name dab dabbuild make```
* ```docker cp dab:/dotsandboxes/build/dotsandboxes.pdf .```

If you want to examine the results more closely, you can commit the
```dab``` container to a new image and run a shell in it:

* ```docker commit dab dabresult```
* ```docker run --rm -ti dabresult /bin/bash```

And when you're finished:

```docker rm dab```

If you change the source files on your local system, you will need to
delete the ```dab``` container, and regenerate the ```dabbuild```
image again (i.e. repeat from the second step). You can avoid this by
instead running a throw-away container in privileged mode and mounting
your local folder into it as a volume:

```docker run --rm -ti --privileged -v `pwd`:/dotsandboxes -w /dotsandboxes dabbase make```

However this may not work on all platforms.

# Building the engine

The engine can also be used from the command line. It is built
separately from the paper, using the standard Cargo mechanism for the
Rust programming language.

First you will need to install the Rust toolchain, if you do not
already have it, according to the instructions on [the Rust
website](https://www.rust-lang.org/).

Then, from the ```engine``` directory, run ```cargo run 3 2``` to
start a new 3-by-2 game. Type ```help``` to see a list of available
commands.

You can also put a list of commands in a file, with the dimensions on
the first line. For example ```cargo run p50bl.pos``` to start from
the 3-by-2 corner discussed in the paper.

Other actions are standard to Cargo. For example ```cargo test``` runs
the unit tests, and ```cargo bench``` runs the benchmarks. Run
```cargo fmt``` before committing, since the build on GitHub checks the
formatting.

# Website and web interface

The website, including the web interface to the engine, is built and
published by the ```Pages``` GitHub Actions workflow whenever master
changes. For how to build, run and develop the web interface, and to
preview the website locally, see [web/README.md](web/README.md).

# Licensing

The material in this repository is Copyright Andrew Medworth
(github@medworth.org.uk) and contributors. Contributors keep the
copyright in their contributions.

The Dots-and-Boxes paper (`dotsandboxes.tex` and the PDF built from
it) is licensed under a Creative Commons license as follows.

<a rel="license" href="http://creativecommons.org/licenses/by-nc-sa/4.0/"><img alt="Creative Commons License" style="border-width:0" src="https://i.creativecommons.org/l/by-nc-sa/4.0/88x31.png" /></a><br /><span xmlns:dct="http://purl.org/dc/terms/" property="dct:title">Dots-and-Boxes</span> by <a xmlns:cc="http://creativecommons.org/ns#" href="https://github.com/amdw/dotsandboxes" property="cc:attributionName" rel="cc:attributionURL">Andrew Medworth</a> is licensed under a <a rel="license" href="http://creativecommons.org/licenses/by-nc-sa/4.0/">Creative Commons Attribution-NonCommercial-ShareAlike 4.0 International License</a>.<br />Based on a work at <a xmlns:dct="http://purl.org/dc/terms/" href="https://github.com/amdw/dotsandboxes" rel="dct:source">https://github.com/amdw/dotsandboxes</a>.

Everything else in this repository, including the software, is licensed
under the [Apache License, Version 2.0](LICENSE.txt), unless marked
otherwise.

Contributions to anything other than the paper are accepted under the
Apache License, Version 2.0. If you would like to contribute to the
paper, please get in touch first, so that we can agree the terms.
