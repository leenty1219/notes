---
title: "locale(_:)"
path: /documentation/foundation/measurement/attributedstyle/locale(_:)
url: https://developer.apple.com/documentation/foundation/measurement/attributedstyle/locale(_:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# locale(_:)

*Instance Method*

Modifies the measurement format style to use the specified locale.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func locale(_ locale: Locale) -> Measurement<UnitType>.AttributedStyle
```

## Parameters

- `locale`: The locale to use when formatting a measurement.

## Return Value

A measurement format style with the specified locale.
