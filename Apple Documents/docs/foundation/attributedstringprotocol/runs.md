---
title: "runs"
path: /documentation/foundation/attributedstringprotocol/runs
url: https://developer.apple.com/documentation/foundation/attributedstringprotocol/runs
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# runs

*Instance Property*

The attributed runs of the attributed string, as a view into the underlying string.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
var runs: AttributedString.Runs { get }
```

## Discussion

Runs begin and end when the attributes for the characters change. Use this property to iterate over the runs with `for`-`in` syntax.

## See Also

### Accessing Views into the Attributed String

- [`characters`](characters.md) — The characters of the attributed string, as a view into the underlying string.
- [`unicodeScalars`](unicodescalars.md) — The Unicode scalars of the attributed string, as a view into the underlying string.
