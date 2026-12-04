---
title: "appendInterpolation(_:bytes:format:privacy:)"
path: /documentation/os/osloginterpolation/appendinterpolation(_:bytes:format:privacy:)
url: https://developer.apple.com/documentation/os/osloginterpolation/appendinterpolation(_:bytes:format:privacy:)
kind: method
module: os
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+"
---

# appendInterpolation(_:bytes:format:privacy:)

*Instance Method*

Appends interpolated pointer data.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+

```swift
mutating func appendInterpolation(_ pointer: @autoclosure @escaping () -> UnsafeRawPointer, bytes: @autoclosure @escaping () -> Int, format: OSLogPointerFormat = .none, privacy: OSLogPrivacy = .auto)
```

## Parameters

- `pointer`: The pointer with the contents you want to add to the message.
- `bytes`: The number of bytes in the pointer data.
- `format`: The format to apply to the pointer. You format pointers as one of several different options. If you don’t specify this parameter, the system doesn’t format the value. For more information, see [`OSLogPointerFormat`](../oslogpointerformat.md).
- `privacy`: The privacy level of the information. If you don’t specify this parameter, the system uses the default rules to determine whether to show the information.

## Discussion

Don’t call this function directly. The system calls it automatically when interpolating values of this type. When specifying the value in your string, you may include any of the indicated parameters to change the default presentation of that value.

## See Also

### Appending Pointer Data

- [`appendInterpolation(_:bytes:format:privacy:attributes:)`](appendinterpolation(__bytes_format_privacy_attributes_)~f29e2e.md) — Appends interpolated pointer data with the specified attributes.
- [`appendInterpolation(_:format:privacy:)`](appendinterpolation(__format_privacy_)-5qaau~992310.md) — Appends an interpolated collection of raw bytes.
- [`appendInterpolation(_:format:privacy:attributes:)`](appendinterpolation(__format_privacy_attributes_)-93lbs~7a76da.md) — Appends an interpolated collection of raw bytes with the specified attributes.
