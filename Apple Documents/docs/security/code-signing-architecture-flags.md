---
title: "Code Signing Architecture Flags"
path: /documentation/security/code-signing-architecture-flags
url: https://developer.apple.com/documentation/security/code-signing-architecture-flags
kind: collectionGroup
module: Security
---

# Code Signing Architecture Flags

*API Collection*

Use these supplemental flags to get static code.

## Overview

These flags supplement the flags described in [`SecCSFlags`](seccsflags.md). Use these additional constants with the `flags` parameter of the [`SecCodeCopyStaticCode(_:_:_:)`](seccodecopystaticcode(______)~51ec8b.md) function.

## Topics

### Constants

- [`kSecCSUseAllArchitectures`](kseccsuseallarchitectures.md) — Flag for requesting all architectures.
