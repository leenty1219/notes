---
title: "Guest Creation Flags"
path: /documentation/security/guest-creation-flags
url: https://developer.apple.com/documentation/security/guest-creation-flags
kind: collectionGroup
module: Security
---

# Guest Creation Flags

*API Collection*

Use these supplemental flags to create a guest object.

## Overview

These flags supplement the flags described in [`SecCSFlags`](seccsflags.md). Use these additional constants with the flags parameter of the [`SecHostCreateGuest`](sechostcreateguest.md) function.

## Topics

### Constants

- [`kSecCSDedicatedHost`](kseccsdedicatedhost.md) — Declares dedicated hosting for the given host.
- [`kSecCSGenerateGuestHash`](kseccsgenerateguesthash.md) — Ask the host to generate the unique binary identifier ([`kSecCodeInfoUnique`](kseccodeinfounique.md)) from the copy on disk at the path given.
