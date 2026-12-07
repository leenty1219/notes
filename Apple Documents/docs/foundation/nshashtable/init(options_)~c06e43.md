---
title: "init(options:)"
path: /documentation/foundation/nshashtable/init(options:)
url: https://developer.apple.com/documentation/foundation/nshashtable/init(options:)
kind: init
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(options:)

*Initializer*

Returns a hash table with given pointer functions options.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(options: NSPointerFunctions.Options = [])
```

## Parameters

- `options`: A bit field that specifies the options for the elements in the hash table. For possible values, see [`NSHashTableOptions`](../nshashtableoptions.md).

## Return Value

A hash table with given pointer functions options.

## See Also

### Convenience Constructors

- [`weakObjects()`](weakobjects().md) — Returns a new hash table for storing weak references to its contents.
