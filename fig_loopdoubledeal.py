#!/usr/bin/env python3

# Copyright 2016 Andrew Medworth (github@medworth.org.uk)
#
# SPDX-License-Identifier: Apache-2.0

"""Illustrate double-dealing move on a loop"""

import svg


def make_original_position(layout):
    """Create original position with loops"""
    pos = svg.StringsAndCoinsPosition(layout)
    other_grid = pos.add_horizontal_loop(10)
    pos.next_line()
    pos.next_line(small=True)
    grid = pos.add_horizontal_loop(10)
    pos.next_line()
    pos.next_line(small=True)
    return [pos, grid, other_grid]

def original(layout, pos):
    """Render original position"""
    layout.add_default_text("Original position:")
    layout.next_grid_position()
    pos.highlight_add_and_move()

def opened(layout, pos, grid):
    """Render position with loop opened"""
    layout.add_default_text("Player $A$ must open a loop:")
    layout.next_grid_position()
    pos.cut_2coin_string(grid[0][3], grid[0][4])
    pos.highlight_add_and_move()

def doubledeal(layout, pos, grid):
    """Render double-dealing move"""
    layout.add_default_text("Player $B$ double-deals:")
    layout.next_grid_position()
    # Ends
    pos.cut_2coin_string(grid[0][0], grid[1][0])
    pos.cut_2coin_string(grid[0][-1], grid[1][-1])
    # Horizontals (leaving [0][0] to [0][1] and [1][0] to [1][1])
    pos.cut_2coin_string(grid[0][1], grid[0][2])
    pos.cut_2coin_string(grid[0][2], grid[0][3])
    pos.cut_2coin_string(grid[1][1], grid[1][2])
    pos.cut_2coin_string(grid[1][2], grid[1][3])
    pos.cut_2coin_string(grid[1][3], grid[1][4])
    pos.highlight_add_and_move(colour="red")


def final(layout, pos, grid, other_grid):
    """Render final position"""
    layout.add_default_text("Player $A$ must now open the final loop:")
    layout.next_grid_position()
    pos.cut_2coin_string(grid[0][0], grid[0][1])
    pos.cut_2coin_string(grid[1][0], grid[1][1])
    pos.cut_2coin_string(other_grid[0][3], other_grid[0][4])
    pos.highlight_add_and_move()
    layout.add_default_text("Player $B$ takes and wins 4--16.")

def main():
    """Entry point"""
    layout = svg.Layout()
    [pos, grid, other_grid] = make_original_position(layout)
    original(layout, pos)
    opened(layout, pos, grid)
    doubledeal(layout, pos, grid)
    final(layout, pos, grid, other_grid)

    layout.render()

if __name__ == "__main__":
    main()
