---
title: "Authorization Rights Flags"
path: /documentation/security/authorization-rights-flags
url: https://developer.apple.com/documentation/security/authorization-rights-flags
kind: collectionGroup
module: Security
---

# Authorization Rights Flags

*API Collection*

Recognize the values the Security Server sets in an authorization item’s flag field.

## Overview

Look for these values in the [`flags`](authorizationitem/flags.md) field of an [`AuthorizationItem`](authorizationitem.md), for example among the set of items in the `authorizedRights` parameter returned by a call to the [`AuthorizationCopyInfo(_:_:_:)`](authorizationcopyinfo(______)~df7e79.md) function.

## Topics

### Constants

- [`kAuthorizationFlagCanNotPreAuthorize`](kauthorizationflagcannotpreauthorize.md) — Indicates the Security Server could not preauthorizethe right.
