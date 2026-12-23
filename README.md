# AMBADASH
A boulder dash clone revolving around memes.

## CONTROLS
All controls can be found in the file `src/key_map.rs`
| Action       | Keyboard      | Controller               |
|--------------|---------------|--------------------------|
| Move Up      | W/arrow up    | Dpad up                  |
| Move Down    | S/arrow down  | Dpad down                |
| Move left    | A/arrow left  | Dpad left                |
| Move right   | D/arrow right | Dpad right               |
| Snap/Confirm | Space         | ps Cross/xb A/nx B       |
| Cancel       | Both Shifts   | ps Circle/xb B/nx A      |
| Pause        | Enter         | ps Options/xb Start/nx + |
| Restart      | Backspace     | ps Share/xb Back/nx -    |

## HOW TO PLAY
The protagonist, your player, left his car keys (plural) in the local
underground "shoe store" and cannot go home to "let off some
steam".  
Your objective is to retrieve all of the keys and exit the level.
The game elements, other than the player, are as follows:  
- Dirt tiles are brown and can be digged by walking through them.
- Rocks are round and gray, can be pushed (upwards too), and fall due to gravity. 
  Therefore, it can hit your character in the head.
- Keys and "gems" are like rocks, but instead of pushing, 
  you collect them by walking through them. All keys must be 
  collected to exit the level but "gems" are optional and bear no
  reward whatsoever. 
- Wooden walls and steel barriers cannot be walked through and 
  cannot be pushed. 
- The exit door looks like a barrier until all keys are collected, at which point you 
  can walk through it to complete the level.
- You can dig dirt and collect keys and gems without moving by also holding Space or the A button
  when you hold a directional button. This is called snapping in many games of the same 
  genre.
- Many elements are to be added statically (hard coded), so stay tuned.

## BUILDING
### Windows, Linux, BSD, and the whole shebang
```bash
cargo build --release
```

### Retro Handhelds (Cross Compilation, Needs Internet)
This process requires docker to be installed.   
run the following command for a plain executable:
```bash
cross build --release --target aarch64-unknown-linux-gnu --features raylib/opengl_es_20
```

or install TaskFIle and use the `build-port-master` task for a PortMaster package:
```bash
go-task build-port-master
```

## LEVEL SPEC
An Ambadash level is encoded in UTF-8.
An ambadash level starts with exactly `----AMBADASH----` on the first line.
The second line specifies the level's title.
The third line specifies the level's author.
Unicode character support is being worked on.
The fourth line is the level's arguments, written like command specific env vars.
The fifth line and onwards is the level's contents represented with ASCII characters.
The character list is as follows:  
| ch |object kind|
|:--:|:----------|
| @  | Player    |
| O  | Rock      |
| k  | Key       |
| c  | "Gem"     |
| .  | Dirt      |
| #  | Wall      |
| =  | Barrier   | 
| E  | Exit      |