---
title: "+(_:_:)"
path: /documentation/foundation/attributedstring/+(_:_:)-8sbsq
url: https://developer.apple.com/documentation/foundation/attributedstring/+(_:_:)-8sbsq
kind: op
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# +(_:_:)

*Operator*

Concatenates two attributed strings.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static func + (lhs: AttributedString, rhs: AttributedString) -> AttributedString
```

## Parameters

- `lhs`: An attributed string to concatenate.
- `rhs`: Another attributed string to concatenate.

## Return Value

The result of concatenating `rhs` to the end of `lhs`.

## See Also

### Combining Attributed Strings

- [`append(_:)`](append(__)~1fd0af.md) — Appends a string to the attributed string.
- [`+(_:_:)`](+(____)-drfc~58228e.md) — Concatenates two attributed strings or substrings.
- [`+=(_:_:)`](+=(____)-4dk88~410469.md) — Appends an attributed string to another attributed string.
- [`+=(_:_:)`](+=(____)-6yimu~68925c.md) — Appends an attributed string or substring to another attributed string.
