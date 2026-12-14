# Twisted Metal 2 — credits

Port: SirDorksAlot, 100% Rust native reimplementation for GamePKG.
Original game: Twisted Metal 2 (PlayStation, 1996), © SingleTrac /
Sony Computer Entertainment. No original game data, disc image, or
extracted assets are included; players supply their own USA PS1 disc.
Behaviour reference: Tokatta007/OpenTM2 (decompiled source). The port
is original Rust written from the decompilation, not a recompilation
of the original binary.
Host: GamePKG (centrexity/GamePKG), v0.1.38 compatibility layer. No
changes to GamePKG.
Validation (port repository, SirDorksAlot/tm2, dev harness only):
220 tests passing, framehash byte-identical twice on all 8 arenas,
worst total-frame mean 3.25 ms, zero frames over 10 ms in the sweep.
No signed package has been built or run in the real host yet; the
package entry `game_tick` is a stub in the staged source (see README).
