---
title: "set(_:forKey:)"
path: /documentation/foundation/userdefaults/set(_:forkey:)-8ab6d
url: https://developer.apple.com/documentation/foundation/userdefaults/set(_:forkey:)-8ab6d
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# set(_:forKey:)

*Instance Method*

Sets the value of the specified key to a property list object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func set(_ value: Any?, forKey defaultName: String)
```

## Parameters

- `value`: The property-list type to store in the defaults database. If you specify an array or dictionary type, those collections must similarly contain only property list types.
- `defaultName`: The key that contains the setting’s name.

## Discussion

Use this method to write property list object types to the defaults store. To store types that aren’t property list objects, archive them to a [`Data`](../data.md) object and use this method to save that data object to the defaults store.

After you call this method, the system generates a [`didChangeNotification`](didchangenotification.md) for registered observers.

## See Also

### Setting the value for a key

- [`set(_:forKey:)`](set(__forkey_)-3nn5m~933eaa.md) — Sets the value of the specified key to a Boolean value.
- [`set(_:forKey:)`](set(__forkey_)-3v852~e659c9.md) — Sets the value of the specified key to an integer.
- [`set(_:forKey:)`](set(__forkey_)-1t5ec~b7328e.md) — Sets the value of the specified key to a floating-point number.
- [`set(_:forKey:)`](set(__forkey_)-2w22f~636ed7.md) — Sets the value of the specified key to a double.
- [`set(_:forKey:)`](set(__forkey_)-2bqjt~253726.md) — Sets the value of the specified key to a URL.
