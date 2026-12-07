---
title: "weakObjects()"
path: /documentation/foundation/nshashtable/weakobjects()
url: https://developer.apple.com/documentation/foundation/nshashtable/weakobjects()
kind: method
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# weakObjects()

*Type Method*

Returns a new hash table for storing weak references to its contents.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func weakObjects() -> NSHashTable<ObjectType>
```

## Return Value

A new hash table that uses the [`weakMemory`](../nspointerfunctions/options/weakmemory.md) options and [`objectPersonality`](../nspointerfunctions/options/objectpersonality.md) and has an initial capacity of `0`.

## See Also

### Convenience Constructors

- [`init(options:)`](init(options_)~c06e43.md) — Returns a hash table with given pointer functions options.
