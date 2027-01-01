#!/usr/bin/env python3

# Copyright 2016 Andrew Medworth (github@medworth.org.uk)
#
# SPDX-License-Identifier: Apache-2.0

"""
Generate SVG diagram for sample game played according
to Berlekamp's winning 3x3 strategy
"""

import svg


def main():
    """Entry point"""
    layout = svg.Layout(grid_width=4, grid_margin=100)
    pos = svg.DotsAndBoxesPosition(3, 3, layout=layout)

    pos.move_highlight_and_add(1, 2, "bottom")
    pos.move_highlight_and_add(1, 2, "left")
    pos.move_highlight_and_add(1, 1, "top")
    pos.move_highlight_and_add(0, 1, "top")
    pos.move_highlight_and_add(2, 1, "top")

    pos.move_highlight_and_add(1, 1, "right")
    pos.move_highlight_and_add(1, 0, "top")
    pos.move_highlight_and_add(0, 1, "left")
    pos.move_highlight_and_add(0, 0, "top")

    pos.move_highlight_and_add(0, 0, "right")
    pos.move_highlight_and_add(0, 0, "left")
    pos.move_highlight_and_add(1, 0, "right")
    pos.move_highlight_and_add(0, 2, "left")

    pos.move_highlight_and_add(2, 0, "top")
    pos.move_highlight_and_add(2, 0, "right")
    pos.move_highlight_and_add(2, 2, "bottom")
    pos.move_highlight_and_add(2, 2, "right")

    pos.move_highlight_and_add(0, 2, "bottom")
    pos.move_highlight_and_add(0, 2, "top")
    pos.move_highlight_and_add(0, 1, "right")

    layout.render()

if __name__ == '__main__':
    main()
