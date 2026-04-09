#! /bin/bash

for iteration in $(seq 100); do
  cat .gemini/dev-prompt.txt | gemini --approval-mode=yolo --model gemini-3.1-pro-preview
done
