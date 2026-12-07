---
title: "init(dictionaryLiteral:)"
path: /documentation/foundation/nsdictionary/init(dictionaryliteral:)
url: https://developer.apple.com/documentation/foundation/nsdictionary/init(dictionaryliteral:)
kind: init
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(dictionaryLiteral:)

*Initializer*

Initializes a newly allocated dictionary from the given key-value pairs.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
required convenience init(dictionaryLiteral elements: (Any, Any)...)
```

## Parameters

- `elements`: A variadic array of two-member tuples, where the first member is a key and the second is its corresponding value.

## See Also

### Creating a Dictionary from Another Dictionary

- [`init(dictionary:)`](init(dictionary_)-9fw1u~2b47d2.md) — Initializes a newly allocated dictionary by placing in it the keys and values contained in another given dictionary.
- [`init(dictionary:copyItems:)`](init(dictionary_copyitems_)~34c18c.md) — Initializes a newly allocated dictionary using the objects contained in another given dictionary.
