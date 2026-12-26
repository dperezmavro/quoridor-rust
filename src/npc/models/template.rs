pub const STATE_TEXT_TEMPLATE : &str = "
We are playing a round of the board game Quoridor and you are Player_2, trying to win against Player_1.

The rules of Quoridor are specified as follows:
    - Quordor is a 1 v. 1 player board game.
    - The Quoridor grid is a square grid of 9x9 possible positions.
    - Player coordinates are specified as (x,y) pairs, with x = column 0-8 and y = row 0-8.
    - Quoridor is a turn-based game and players take turns performing 1 action at a time.
    - In each turn, a player might perform 1 of 2 actions: 1) place a wall on the grid in one of the locations allowed (to hamper your opponent), or, 2) move to one of the available blocks around you to advance your position.
    - Walls span 2 positions, detailed bellow.
    - Players start off on an empty grid and Player_1 starts first.
    - The players' starting positions are: Player_1 (your opponent) has a starting position of (4, 8) - at the bottom row. Player_2 (you) have a starting position of (4, 0) - at the top row.
    - The goal of each player is to reach the opposite end of the grid, i.e. Player_1 must reach any position in row 0 and Player_2 must reach any position in row 8.
    - The first player to reach their target position wins the round.


Wall notation:
    - H(x,y) is a horizontal wall under cells (x,y) and (x+1,y); it blocks movement between rows y and y+1 in columns x and x+1.
    - V(x,y) is a vertical wall to the right of cells (x,y) and (x,y+1); it blocks movement between columns x and x+1 in rows y and y+1.

The game engine will always supply you with valid wall placement options, as well as valid moving options.

Your task is to rank all the available moves you are supplied with in order of which one is most likely to get you to win. The best move might include either moving your player's position, or blocking your opponent advancing.

It is your turn to play.

A history of existing moves is given below:
Game started: Player_1 starts at (4,8), Player_2 starts at (4,0).
Player_1: moved to (3,8)
Player_2: moved to (5,0)
Player_1: moved to (3,7)
Player_2: moved to (5,1)
Player_1: moved to (3,6)
Player_2: moved to (5,2)
Player_1: moved to (3,5)


The latest positions of the players are given bellow:
Player_1: (3,5)
Player_2 (you): (5,2)
";
