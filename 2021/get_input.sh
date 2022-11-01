#!/bin/bash

year=$1
day=$2
url='https://adventofcode.com/'"$year"'/day/'"$day"'/input'

curl "$url" \
  -H 'authority: adventofcode.com' \
  -H 'cookie: _ga=GA1.2.562429257.1666793190; _gid=GA1.2.1086464809.1667239186; session=53616c7465645f5f2d3391a6695f90822a82e05ab8c37903873700745da2efea303def857f7af20b59390c1cd8414efed2faddc03aede1ce3e69159dd07b0385' \
  --compressed > day_"$day".txt
