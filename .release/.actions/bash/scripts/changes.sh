#!/usr/bin/env bash

if [[ -n "$CHANGES_FILE" ]]; then
  if [[ -n "$CHANGES" ]]; then
    echo "compare-changes: set only one of 'changes' or 'changes-file'" >&2
    exit 1
  fi
  [[ "$CHANGES_FILE" == /* ]] || CHANGES_FILE="$GITHUB_WORKSPACE/$CHANGES_FILE"
  exec < "$CHANGES_FILE"
  CHANGES=-
elif [[ -z "$CHANGES" ]]; then
  echo "compare-changes: set 'changes' or 'changes-file'" >&2
  exit 1
fi
