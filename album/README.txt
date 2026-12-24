Levi's album

Put the photos Levi should drag onto the screen in this folder (JPG, PNG, WebP, GIF, BMP; HEIC if Windows can open it).
A short recording saved here as bark.wav becomes his real bark.

A dev build uses this folder as it is:   cargo run --profile fast --features dev
To put the album into the app itself:    target\fast\Levi.exe --bake      then build as usual

Baking shrinks each photo and leaves out its name, location and other hidden data.
Your originals are never changed. Anyone with the finished app can see the photos in it.
