#!/bin/sh
"/c/Program Files/Blender Foundation/Blender 4.2/blender.exe" -b --factory-startup -P "$1" 2>&1 | grep -vE 'TBB|^$|Blender|Time:'
