---
title: "descriptor"
path: /documentation/foundation/nsscriptobjectspecifier/descriptor
url: https://developer.apple.com/documentation/foundation/nsscriptobjectspecifier/descriptor
kind: property
module: Foundation
platforms: "macOS 10.5+"
---

# descriptor

*Instance Property*

Returns an Apple event descriptor that represents the receiver.

**Availability:** macOS 10.5+

```swift
@NSCopying var descriptor: NSAppleEventDescriptor? { get }
```

## Return Value

An Apple event descriptor of type `typeObjectSpecifier`.

## Discussion

If the receiver was created with [`init(descriptor:)`](init(descriptor_)~18223b.md), the passed-in descriptor is returned. Otherwise, a new descriptor is created and returned, autoreleased.
