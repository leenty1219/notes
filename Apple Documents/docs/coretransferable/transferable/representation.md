---
title: "Representation"
path: /documentation/coretransferable/transferable/representation
url: https://developer.apple.com/documentation/coretransferable/transferable/representation
kind: associatedtype
module: Core Transferable
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# Representation

*Associated Type*

The type of the representation used to import and export the item.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
associatedtype Representation : TransferRepresentation
```

## Discussion

Swift infers this type from the return value of the [`transferRepresentation`](transferrepresentation.md) property.

## See Also

### Implementing a transfer representation

- [`transferRepresentation`](transferrepresentation.md) — The representation used to import and export the item.
