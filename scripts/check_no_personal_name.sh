#!/bin/sh
name=$(git config user.name)
[ -z "$name" ] && exit 0
if git grep -nIF "$name"; then
	echo "tracked files contain the git user name, project files carry no personal names"
	exit 1
fi
