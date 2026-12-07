---
title: "unicodeScalars"
path: /documentation/foundation/attributedsubstring/unicodescalars
url: https://developer.apple.com/documentation/foundation/attributedsubstring/unicodescalars
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# unicodeScalars

*Instance Property*

The Unicode scalars of the attributed string, as a view into the underlying string.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
var unicodeScalars: AttributedString.UnicodeScalarView { get }
```

## See Also

### Accessing Views into the Attributed Substring

- [`characters`](characters.md) — The characters of the attributed string, as a view into the underlying string.
- [`AttributedString.CharacterView`](../attributedstring/characterview.md) — A view into the underlying storage of the attributed string, as Unicode characters.
- [`AttributedString.UnicodeScalarView`](../attributedstring/unicodescalarview.md) — A view into the underlying storage of the attributed string, as Unicode scalars.
- [`runs`](runs.md) — The attributed runs of the attributed string, as a view into the underlying string.
- [`AttributedString.Runs`](../attributedstring/runs-swift.struct.md) — An iterable view into segments of the attributed string, each of which indicates where a run of identical attributes begins or ends.
