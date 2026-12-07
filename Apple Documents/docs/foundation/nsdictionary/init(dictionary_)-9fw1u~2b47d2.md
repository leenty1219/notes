---
title: "init(dictionary:)"
path: /documentation/foundation/nsdictionary/init(dictionary:)-9fw1u
url: https://developer.apple.com/documentation/foundation/nsdictionary/init(dictionary:)-9fw1u
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(dictionary:)

*Initializer*

Initializes a newly allocated dictionary by placing in it the keys and values contained in another given dictionary.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
convenience init(dictionary otherDictionary: [AnyHashable : Any])
```

## Parameters

- `otherDictionary`: A dictionary containing the keys and values with which to initialize the new dictionary.

## Return Value

An initialized dictionary—which might be different than the original receiver—containing the keys and values found in `otherDictionary`.

## See Also

### Creating a Dictionary from Another Dictionary

- [`init(dictionary:copyItems:)`](init(dictionary_copyitems_)~34c18c.md) — Initializes a newly allocated dictionary using the objects contained in another given dictionary.
- [`init(dictionaryLiteral:)`](init(dictionaryliteral_)~954fca.md) — Initializes a newly allocated dictionary from the given key-value pairs.
