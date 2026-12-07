---
title: "allowFragments"
path: /documentation/foundation/jsonserialization/readingoptions/allowfragments
url: https://developer.apple.com/documentation/foundation/jsonserialization/readingoptions/allowfragments
kind: property
module: Foundation
platforms: "iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.7+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# allowFragments

*Type Property*

A deprecated option that specifies that the parser should allow top-level objects that aren’t arrays or dictionaries.

**Availability:** iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.7+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
static var allowFragments: JSONSerialization.ReadingOptions { get }
```

## See Also

### Reading Options

- [`mutableContainers`](mutablecontainers.md) — Specifies that arrays and dictionaries in the returned object are mutable.
- [`mutableLeaves`](mutableleaves.md) — Specifies that leaf strings in the JSON object graph are mutable.
- [`fragmentsAllowed`](fragmentsallowed.md) — Specifies that the parser allows top-level objects that aren’t arrays or dictionaries.
- [`json5Allowed`](json5allowed.md) — Specifies that reading serialized JSON data supports the JSON5 syntax.
- [`topLevelDictionaryAssumed`](topleveldictionaryassumed.md) — Specifies that the parser assumes the top level of the JSON data is a dictionary, even if it doesn’t begin and end with curly braces.
