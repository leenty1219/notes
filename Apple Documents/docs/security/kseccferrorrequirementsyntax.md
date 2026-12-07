---
title: "kSecCFErrorRequirementSyntax"
path: /documentation/security/kseccferrorrequirementsyntax
url: https://developer.apple.com/documentation/security/kseccferrorrequirementsyntax
kind: var
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# kSecCFErrorRequirementSyntax

*Global Variable*

A key whose value is a string containing a compilation error generated when parsing a requirement.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
let kSecCFErrorRequirementSyntax: CFString
```

## Discussion

This key is present when a call to the [`SecRequirementCreateWithStringAndErrors(_:_:_:_:)`](secrequirementcreatewithstringanderrors(________)~4390bd.md) function results in a compilation error during the processing of the code requirement string.
