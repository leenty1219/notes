---
title: "set(_:forKey:)"
path: /documentation/foundation/userdefaults/set(_:forkey:)-1t5ec
url: https://developer.apple.com/documentation/foundation/userdefaults/set(_:forkey:)-1t5ec
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# set(_:forKey:)

*Instance Method*

Sets the value of the specified key to a floating-point number.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func set(_ value: Float, forKey defaultName: String)
```

## Parameters

- `value`: The floating-point value to store in the defaults database.
- `defaultName`: The key that contains the setting’s name.

## Discussion

This method places the floating-point value in an [`NSNumber`](../nsnumber.md) type before writing the key and value to the defaults database. After you call this method, the system generates a [`didChangeNotification`](didchangenotification.md) for registered observers.

## See Also

### Setting the value for a key

- [`set(_:forKey:)`](set(__forkey_)-3nn5m~933eaa.md) — Sets the value of the specified key to a Boolean value.
- [`set(_:forKey:)`](set(__forkey_)-3v852~e659c9.md) — Sets the value of the specified key to an integer.
- [`set(_:forKey:)`](set(__forkey_)-2w22f~636ed7.md) — Sets the value of the specified key to a double.
- [`set(_:forKey:)`](set(__forkey_)-2bqjt~253726.md) — Sets the value of the specified key to a URL.
- [`set(_:forKey:)`](set(__forkey_)-8ab6d~74b133.md) — Sets the value of the specified key to a property list object.
