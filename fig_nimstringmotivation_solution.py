#!/usr/bin/env python3

# Copyright 2017 Andrew Medworth (github@medworth.org.uk)
#
# SPDX-License-Identifier: Apache-2.0

"""Generate SVG diagram for Figure 25 from page 50 of Berlekamp's book"""

import fig_nimstringmotivation


def main():
    """Entry point"""
    (pos, grid) = fig_nimstringmotivation.make_position()
    pos.cut_ground_string(grid[0][3], direction="down")
    pos.cut_ground_string(grid[0][3], direction="left")
    pos.cut_2coin_string(grid[0][3], grid[1][3])
    pos.highlight_pending_moves(colour="black", thickness=3)
    pos.render()

if __name__ == '__main__':
    main()
