#!/usr/bin/env python3

# Copyright 2016 Andrew Medworth (github@medworth.org.uk)
#
# SPDX-License-Identifier: Apache-2.0

"""Generate drawn loony endgame position"""

import svg


def main():
    """Entry point"""
    pos = svg.StringsAndCoinsPosition()
    pos.add_horizontal_loop(4)
    pos.move_right()
    pos.add_horizontal_loop(4)
    pos.render()

if __name__ == "__main__":
    main()
