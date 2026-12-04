---
title: "Code Attributes"
path: /documentation/security/code-attributes
url: https://developer.apple.com/documentation/security/code-attributes
kind: collectionGroup
module: Security
---

# Code Attributes

*API Collection*

Specify these keys from the attribute dictionary when you create a static code instance.

## Overview

Use these keys in the attribute dictionary when calling the [`SecStaticCodeCreateWithPathAndAttributes(_:_:_:_:)`](secstaticcodecreatewithpathandattributes(________)~cf3922.md) function.

## Topics

### Constants

- [`kSecCodeAttributeArchitecture`](kseccodeattributearchitecture.md) — A key whose value is a string that indicates an architecture, such as `i386` or `x86_64`.
- [`kSecCodeAttributeSubarchitecture`](kseccodeattributesubarchitecture.md) — A key whose value is a string indicating a specific processor type, such as `i686` or `core2`.
- [`kSecCodeAttributeBundleVersion`](kseccodeattributebundleversion.md) — A key whose value indicates the bundle version.
- [`kSecCodeAttributeUniversalFileOffset`](kseccodeattributeuniversalfileoffset.md) — A key whose value indicates the offset of a Mach-O specific slice of a universal Mach-O file.
