---
title: "init(sharedKeySet:)"
path: /documentation/foundation/nsmutabledictionary/init(sharedkeyset:)
url: https://developer.apple.com/documentation/foundation/nsmutabledictionary/init(sharedkeyset:)
kind: init
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(sharedKeySet:)

*Initializer*

Creates a mutable dictionary which is optimized for dealing with a known set of keys.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(sharedKeySet keyset: Any)
```

## Parameters

- `keyset`: The `keyset`, created by the [`NSDictionary`](../nsdictionary.md) class method [`sharedKeySet(forKeys:)`](../nsdictionary/sharedkeyset(forkeys_)~d3f113.md).

  > **Important**
>
>  If `keyset` is `nil`, an exception is raised. If `keyset` is not an object returned by [`sharedKeySet(forKeys:)`](../nsdictionary/sharedkeyset(forkeys_)~d3f113.md), an exception is raised.

## Return Value

A new mutable dictionary optimized for a known set of keys.

## Discussion

Keys that are not in the key set can still be set in the dictionary, but that usage is not optimal.

## See Also

### Creating and Initializing a Mutable Dictionary

- [`init(capacity:)`](init(capacity_)~5a10cc.md) — Initializes a newly allocated mutable dictionary, allocating enough memory to hold `numItems` entries.
- [`init()`](init().md) — Initializes a newly allocated mutable dictionary.
