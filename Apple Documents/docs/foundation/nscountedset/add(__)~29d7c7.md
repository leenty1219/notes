---
title: "add(_:)"
path: /documentation/foundation/nscountedset/add(_:)
url: https://developer.apple.com/documentation/foundation/nscountedset/add(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# add(_:)

*Instance Method*

Adds a given object to the set.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func add(_ object: Any)
```

## Parameters

- `object`: The object to add to the set.

## Discussion

If `object` is already a member, [`add(_:)`](add(__)~29d7c7.md) increments the count associated with the object. If `object` is not already a member, it is sent a [`retain`](../../objectivec/nsobject-c.protocol/retain.md) message.

## See Also

### Adding and Removing Entries

- [`remove(_:)`](remove(__)~429b14.md) — Removes a given object from the set.
