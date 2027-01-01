#!/usr/bin/env python3

# Copyright 2016 Andrew Medworth (github@medworth.org.uk)
#
# SPDX-License-Identifier: Apache-2.0

"""Generate SVG diagram for Exercise 3.12 from Berlekamp's book"""

import svg


def main():
    """Entry point"""
    pos = svg.StringsAndCoinsPosition()
    grid = pos.create_dotsandboxes_start(5, 5)

    # Just make the moves in any order - it doesn't have to be sensible
    pos.cut_ground_string(grid[0][0], direction="up")
    pos.cut_ground_string(grid[1][0], direction="up")
    pos.cut_ground_string(grid[2][0], direction="up")
    pos.cut_ground_string(grid[3][0], direction="up")
    pos.cut_ground_string(grid[4][0], direction="up")

    pos.cut_ground_string(grid[0][1], direction="left")

    pos.cut_ground_string(grid[4][2], direction="right")
    pos.cut_ground_string(grid[4][3], direction="right")
    pos.cut_ground_string(grid[4][4], direction="right")

    pos.cut_ground_string(grid[3][4], direction="down")
    pos.cut_ground_string(grid[4][4], direction="down")

    pos.cut_2coin_string(grid[2][0], grid[3][0])
    pos.cut_2coin_string(grid[0][0], grid[0][1])
    pos.cut_2coin_string(grid[1][1], grid[2][1])
    pos.cut_2coin_string(grid[1][1], grid[1][2])
    pos.cut_2coin_string(grid[2][1], grid[3][1])
    pos.cut_2coin_string(grid[3][1], grid[3][2])
    pos.cut_2coin_string(grid[4][1], grid[4][2])
    pos.cut_2coin_string(grid[0][2], grid[0][3])
    pos.cut_2coin_string(grid[0][2], grid[1][2])
    pos.cut_2coin_string(grid[0][3], grid[1][3])
    pos.cut_2coin_string(grid[0][4], grid[1][4])
    pos.cut_2coin_string(grid[2][2], grid[2][3])
    pos.cut_2coin_string(grid[2][2], grid[3][2])
    pos.cut_2coin_string(grid[2][3], grid[2][4])
    pos.cut_2coin_string(grid[3][3], grid[3][4])
    pos.cut_2coin_string(grid[3][3], grid[4][3])
    pos.cut_2coin_string(grid[1][4], grid[2][4])

    pos.make_pending_moves()

    pos.cut_2coin_string(grid[4][0], grid[4][1])
    pos.highlight_pending_moves(colour="black", thickness=3)

    pos.render()

if __name__ == '__main__':
    main()
