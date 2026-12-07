---
title: "appendInterpolation(_:format:align:privacy:attributes:)"
path: /documentation/os/osloginterpolation/appendinterpolation(_:format:align:privacy:attributes:)-8bi90
url: https://developer.apple.com/documentation/os/osloginterpolation/appendinterpolation(_:format:align:privacy:attributes:)-8bi90
kind: method
module: os
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+"
---

# appendInterpolation(_:format:align:privacy:attributes:)

*Instance Method*

Appends an interpolated double with the specified attributes.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+

```swift
mutating func appendInterpolation(_ number: @autoclosure @escaping () -> Double, format: OSLogFloatFormatting = .fixed, align: OSLogStringAlignment = .none, privacy: OSLogPrivacy = .auto, attributes: String)
```

## Parameters

- `number`: The interpolated double. The system automatically wraps this value in a closure.
- `format`: The format to apply to the value when the system renders it in a log message. For more information, see [`OSLogFloatFormatting`](../oslogfloatformatting.md). The default value is [`fixed`](../oslogfloatformatting/fixed.md).
- `align`: The alignment and minimum number of columns to use when the system renders the value in a log message. For more information, see [`OSLogStringAlignment`](../oslogstringalignment.md). The default value is [`none`](../oslogstringalignment/none.md).
- `privacy`: The privacy level of the value, which the system applies when it renders the value in a log message. For more information, see [`OSLogPrivacy`](../oslogprivacy.md). The default value is [`auto`](../oslogprivacy/auto.md).
- `attributes`: Additional information about the value. Tools that process log messages interpret these attributes, which you typically provide as key-value pairs. For example, Instruments processes any  e_ngineering types_ you embed in this value. For more information, see [Instruments Developer Help](https://help.apple.com/instruments/developer/mac/current/#/devcd5016d31).

## Discussion

> **Important**
>
>  You don’t call this method directly. Instead, the framework calls it automatically when you append an interpolated double to a log message.

## See Also

### Appending Doubles

- [`appendInterpolation(_:format:align:privacy:)`](appendinterpolation(__format_align_privacy_)-6mu00~e23601.md) — Appends an interpolated double.
