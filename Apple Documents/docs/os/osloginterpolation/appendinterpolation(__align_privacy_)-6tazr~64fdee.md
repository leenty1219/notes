---
title: "appendInterpolation(_:align:privacy:)"
path: /documentation/os/osloginterpolation/appendinterpolation(_:align:privacy:)-6tazr
url: https://developer.apple.com/documentation/os/osloginterpolation/appendinterpolation(_:align:privacy:)-6tazr
kind: method
module: os
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+"
---

# appendInterpolation(_:align:privacy:)

*Instance Method*

Appends an interpolated string.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+

```swift
mutating func appendInterpolation(_ argumentString: @autoclosure @escaping () -> String, align: OSLogStringAlignment = .none, privacy: OSLogPrivacy = .auto)
```

## Parameters

- `argumentString`: The interpolated string value to add to the message.
- `align`: The alignment to apply to the string. Use this parameter to specify the width of the column that contains the data, and the alignment of the data within that column. If you don’t specify this parameter, the system doesn’t align the value.
- `privacy`: The privacy level of the information. If you don’t specify this parameter, the default rules redact the string’s value.

## Discussion

Don’t call this function directly. The system calls it automatically when interpolating values of this type. When specifying the value in your string, you may include any of the indicated parameters to change the default presentation of that value.

## See Also

### Appending Strings

- [`appendInterpolation(_:align:privacy:attributes:)`](appendinterpolation(__align_privacy_attributes_)-7g68v~1f87bd.md) — Appends an interpolated string with the specified attributes.
