---
title: "appendInterpolation(_:format:align:privacy:)"
path: /documentation/os/osloginterpolation/appendinterpolation(_:format:align:privacy:)-81jbm
url: https://developer.apple.com/documentation/os/osloginterpolation/appendinterpolation(_:format:align:privacy:)-81jbm
kind: method
module: os
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+"
---

# appendInterpolation(_:format:align:privacy:)

*Instance Method*

Appends an interpolated unsigned 64-bit integer.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+

```swift
mutating func appendInterpolation(_ number: @autoclosure @escaping () -> UInt64, format: OSLogIntegerFormatting = .decimal, align: OSLogStringAlignment = .none, privacy: OSLogPrivacy = .auto)
```

## Parameters

- `number`: The unsigned 64-bit integer value to add to the message.
- `format`: The format to apply to the integer value. You format integers as decimal, hexadecimal, or octal values. If you don’t specify this parameter, the default format uses a decimal value. For more information, see [`OSLogIntegerFormatting`](../oslogintegerformatting.md).
- `align`: The alignment to apply to the value. Use this parameter to specify the width of the column containing the data, and the alignment of the data within that column. If you don’t specify this parameter, the system doesn’t align the value.
- `privacy`: The privacy level of the information. If you don’t specify this parameter, the system uses the default rules to determine whether to show the information.

## Discussion

Don’t call this function directly. The system calls it automatically when interpolating values of this type. When specifying the value in your string, you may include any of the indicated parameters to change the default presentation of that value.

## See Also

### Appending Unsigned Integers

- [`appendInterpolation(_:format:align:privacy:)`](appendinterpolation(__format_align_privacy_)-20jin~1e6cbb.md) — Appends an interpolated unsigned integer.
- [`appendInterpolation(_:format:align:privacy:)`](appendinterpolation(__format_align_privacy_)-4qvu9~6aa87a.md) — Appends an interpolated unsigned 8-bit integer.
- [`appendInterpolation(_:format:align:privacy:)`](appendinterpolation(__format_align_privacy_)-7k91g~dcc008.md) — Appends an interpolated unsigned 16-bit integer.
- [`appendInterpolation(_:format:align:privacy:)`](appendinterpolation(__format_align_privacy_)-2i3qh~ceee43.md) — Appends an interpolated unsigned 32-bit integer.
