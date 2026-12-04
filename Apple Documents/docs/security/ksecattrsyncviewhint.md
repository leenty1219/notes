---
title: "kSecAttrSyncViewHint"
path: /documentation/security/ksecattrsyncviewhint
url: https://developer.apple.com/documentation/security/ksecattrsyncviewhint
kind: var
module: Security
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kSecAttrSyncViewHint

*Global Variable*

A key with a value that’s a string that provides a sync view hint.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kSecAttrSyncViewHint: CFString
```

## Discussion

The corresponding value is of type [`CFString`](../corefoundation/cfstring.md), and is included as part of the primary key of an item. It can be used to help distinguish Sync Views when defining their queries.
