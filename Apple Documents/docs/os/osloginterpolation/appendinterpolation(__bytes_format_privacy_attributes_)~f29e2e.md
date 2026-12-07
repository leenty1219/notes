---
title: "appendInterpolation(_:bytes:format:privacy:attributes:)"
path: /documentation/os/osloginterpolation/appendinterpolation(_:bytes:format:privacy:attributes:)
url: https://developer.apple.com/documentation/os/osloginterpolation/appendinterpolation(_:bytes:format:privacy:attributes:)
kind: method
module: os
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+"
---

# appendInterpolation(_:bytes:format:privacy:attributes:)

*Instance Method*

Appends interpolated pointer data with the specified attributes.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+

```swift
mutating func appendInterpolation(_ pointer: @autoclosure @escaping () -> UnsafeRawPointer, bytes: @autoclosure @escaping () -> Int, format: OSLogPointerFormat = .none, privacy: OSLogPrivacy = .auto, attributes: String)
```

## Parameters

- `pointer`: The interpolated pointer data. The system automatically wraps this value in a closure.
- `bytes`: The size of the pointer in bytes.
- `format`: The format to apply to the value when the system renders it in a log message. For more information, see [`OSLogPointerFormat`](../oslogpointerformat.md). The default value is [`OSLogPointerFormat.none`](../oslogpointerformat/none.md).
- `privacy`: The privacy level of the value, which the system applies when it renders the value in a log message. For more information, see [`OSLogPrivacy`](../oslogprivacy.md). The default value is [`auto`](../oslogprivacy/auto.md).
- `attributes`: Additional information about the value. Tools that process log messages interpret these attributes, which you typically provide as key-value pairs. For example, Instruments processes any  e_ngineering types_ you embed in this value. For more information, see [Instruments Developer Help](https://help.apple.com/instruments/developer/mac/current/#/devcd5016d31).

## Discussion

> **Important**
>
>  You don’t call this method directly. Instead, the framework calls it automatically when you append interpolated pointer data to a log message.

## See Also

### Appending Pointer Data

- [`appendInterpolation(_:bytes:format:privacy:)`](appendinterpolation(__bytes_format_privacy_)~ad32c3.md) — Appends interpolated pointer data.
- [`appendInterpolation(_:format:privacy:)`](appendinterpolation(__format_privacy_)-5qaau~992310.md) — Appends an interpolated collection of raw bytes.
- [`appendInterpolation(_:format:privacy:attributes:)`](appendinterpolation(__format_privacy_attributes_)-93lbs~7a76da.md) — Appends an interpolated collection of raw bytes with the specified attributes.
