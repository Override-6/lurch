# The course's files

Every lesson, the chains it is made of and the yard it is practised on. The trainer has these
built in. To change one without building, put a file of the same name under
`~/.config/lurch/course/` (`lessons/`, `chains/` or `yards/`); a file with a new name is added.
The trainer says which line of a file it could not read and goes on with the built-in course.

A line starting with `#` is a comment.

## `lessons/NN-name.lesson`

Lessons come in the order of their files' names, each on a floor of its own with nothing but its yard.

| Line | |
|---|---|
| `name` | as shown; best scores are kept by it |
| `tier` | the heading it is listed under; the drill leaves out tiers starting with `1` |
| `about` | one or two sentences |
| `yard` | a file of `yards/`, without its ending; `flat` if left out |
| `goal` | what the result is measured by: `speed`, `turn`, `height`, `travel` or `stay` (back where it began after every lap) for a loop, or `free` for no chain |
| `turn` | how fast the ideal run turns its view, in degrees a second; 600 if left out |
| `laps` | how many times round a loop in a row make the lesson; 3 if left out |

Then the chain, for the left side; the right side is its mirror image. The first step is the
run-up.

| Line | |
|---|---|
| `do NAME` | the steps of `chains/NAME.chain` |
| `step TEXT` | a new input, and what to call it; the lines after it say what it is |
| `hold KEYS` | the keys down once it is in: `forward back left right crouch`; none if left out |
| `tap KEY` | a key pressed anew: any of those, `jump` or `use`; `tap forward x6` for six times |
| `due MOMENT` | when: see below; `now` if left out |
| `within S` | how long after its moment it still counts, in seconds; 0.1 if left out |
| `look DEG` | where to look by then, in degrees left of the way the lesson faces |
| `airborne` | only worth anything in the air |
| `loop` | the steps after it are done over and over, to travel by them; the last of them is what starts it again. `loop other side` mirrors every other time round |

Moments: `now` (once the input before is in), `after S` (seconds after it), `next frame`,
`speed V` (units a second), `along X` (units ahead of the start), `slide ready` (the slide's
boost is safe to jump with), `landed`, `on wall`, `on zipline`, `mantling`, `glide window` (a
jump now and a crouch a frame later superglide).

## `chains/NAME.chain`

Steps alone, for lessons to `do`.

## `yards/NAME.yard`

In units, x ahead, y left and z up from where the lesson starts.

| Line | |
|---|---|
| `block X0 Y0 Z0  X1 Y1 Z1` | a box between two corners |
| `ramp X0 Y0 Z0  X1 Y1 Z1` | a slope up along x, from `Z0` to `Z1` |
| `zipline X Y  Z0 Z1` | a vertical zipline |
