---
title: "always(includingZero:)"
path: /documentation/foundation/numberformatstyleconfiguration/signdisplaystrategy/always(includingzero:)
url: https://developer.apple.com/documentation/foundation/numberformatstyleconfiguration/signdisplaystrategy/always(includingzero:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# always(includingZero:)

*Type Method*

A strategy to always display sign symbols.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static func always(includingZero: Bool = true) -> NumberFormatStyleConfiguration.SignDisplayStrategy
```

## Parameters

- `includingZero`: A Boolean value that determines whether the format style should apply sign characters to zero values. Defaults to `true`.

## Return Value

A strategy to always display sign symbols, with the given behavior for zero values.

## See Also

### Sign display strategies

- [`automatic`](automatic.md) — A strategy to automatically configure locale-appropriate sign display behavior.
- [`never`](never.md) — A strategy to never display sign symbols.
