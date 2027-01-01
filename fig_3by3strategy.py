#!/usr/bin/env python3

# Copyright 2016 Andrew Medworth (github@medworth.org.uk)
#
# SPDX-License-Identifier: Apache-2.0

"""Generate SVG diagram for Berlekamp's winning 3x3 strategy"""

import svg


def main():
    """Entry point"""
    layout = svg.Layout(default_thickness=3)
    pos = svg.DotsAndBoxesPosition(3, 3, layout)

    pos.make_move(0, 0, "bottom")
    pos.make_move(0, 2, "right")
    pos.make_move(2, 2, "top")
    pos.make_move(2, 0, "left")

    pos.render()

if __name__ == '__main__':
    main()
