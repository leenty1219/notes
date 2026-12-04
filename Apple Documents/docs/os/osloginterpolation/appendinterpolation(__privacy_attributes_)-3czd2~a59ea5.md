---
title: "appendInterpolation(_:privacy:attributes:)"
path: /documentation/os/osloginterpolation/appendinterpolation(_:privacy:attributes:)-3czd2
url: https://developer.apple.com/documentation/os/osloginterpolation/appendinterpolation(_:privacy:attributes:)-3czd2
kind: method
module: os
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+"
---

# appendInterpolation(_:privacy:attributes:)

*Instance Method*

Appends an interpolated object description with the specified attributes.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+

```swift
mutating func appendInterpolation(_ argumentObject: @autoclosure @escaping () -> NSObject, privacy: OSLogPrivacy = .auto, attributes: String)
```

## Parameters

- `argumentObject`: The interpolated object, which the system automatically wraps in a closure. The object itself doesn’t appear in the log message. Instead, the system calls the object’s [`description`](../../objectivec/nsobjectprotocol/description.md) method and incorporates the value it returns.
- `privacy`: The privacy level of the interpolated value, which the system applies when it renders the value in a log message. For more information, see [`OSLogPrivacy`](../oslogprivacy.md). The default value is [`auto`](../oslogprivacy/auto.md).
- `attributes`: Additional information about the interpolated value. Tools that process log messages interpret these attributes, which you typically provide as key-value pairs. For example, Instruments processes any e_ngineering types_ you embed in this value. For more information, see [Instruments Developer Help](https://help.apple.com/instruments/developer/mac/current/#/devcd5016d31).

## Discussion

> **Important**
>
>  You don’t call this method directly. Instead, the framework calls it automatically when you append an interpolated object description to a log message.

## See Also

### Appending Objects

- [`appendInterpolation(_:privacy:)`](appendinterpolation(__privacy_)~8e7e9b.md) — Appends an interpolated object description.
