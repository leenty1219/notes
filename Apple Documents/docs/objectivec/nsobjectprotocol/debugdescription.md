---
title: "debugDescription"
path: /documentation/objectivec/nsobjectprotocol/debugdescription
url: https://developer.apple.com/documentation/objectivec/nsobjectprotocol/debugdescription
kind: property
module: Objective-C Runtime
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# debugDescription

*Instance Property*

A textual representation of the receiver to use with a debugger.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
optional var debugDescription: String { get }
```

## Return Value

A string that describes the object for debugging purposes.

## Discussion

The debugger’s `po` command uses this property to create a textual representation of the object suitable for display in the debugger. The default implemention returns the same value as [`description`](description.md). Override either property to provide custom object descriptions.

## See Also

### Describing Objects

- [`description`](description.md) — A textual representation of the receiver.
