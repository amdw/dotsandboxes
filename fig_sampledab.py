#!/usr/bin/env python3

# Copyright 2016 Andrew Medworth (github@medworth.org.uk)
#
# SPDX-License-Identifier: Apache-2.0

"""Render SVG of example dots-and-boxes game"""

import svg


def main():
    """Entry point"""
    layout = svg.Layout(grid_width=4, grid_margin=100)
    pos = svg.DotsAndBoxesPosition(2, 2, layout=layout)
    pos.add_to_layout()
    layout.next_grid_position()
    pos.move_highlight_and_add(0, 0, "right")
    pos.move_highlight_and_add(1, 0, "right")
    pos.move_highlight_and_add(0, 0, "bottom")
    pos.move_highlight_and_add(0, 1, "right")
    pos.move_highlight_and_add(1, 1, "bottom")
    pos.move_highlight_and_add(0, 0, "left")
    pos.move_highlight_and_add(0, 0, "top")
    pos.move_highlight_and_add(0, 1, "left")
    pos.move_highlight_and_add(0, 1, "bottom")
    pos.move_highlight_and_add(1, 1, "right")
    pos.move_highlight_and_add(1, 1, "top")
    pos.move_highlight_and_add(1, 0, "top")
    layout.render()

if __name__ == "__main__":
    main()
