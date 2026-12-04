---
title: "set(_:forKey:)"
path: /documentation/foundation/userdefaults/set(_:forkey:)-2bqjt
url: https://developer.apple.com/documentation/foundation/userdefaults/set(_:forkey:)-2bqjt
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# set(_:forKey:)

*Instance Method*

Sets the value of the specified key to a URL.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func set(_ url: URL?, forKey defaultName: String)
```

## Parameters

- `url`: The value to store in the defaults database.
- `defaultName`: The key that contains the setting’s name.

## Discussion

This method handles file URLs differently than other types of URLs. For most URLs, the method stores the URL object as the root object of a [`Data`](../data.md) archive. If `url` contains a path to a file in the home directory, this method replaces the home directory portion of the path with a tilde (~) character before generating the data object. When you read the value back, the system expands the tilde character to the current home directory path.

If the location of a file might change, don’t use a file URL to specify its location. Instead, create a bookmark URL using the [`bookmarkData(withContentsOf:)`](../nsurl/bookmarkdata(withcontentsof_)~9b604e.md) method and save that URL instead. Bookmark URLs store additional information about the file so the system can locate the file later, even if the path to that file changes.

After you call this method, the system generates a [`didChangeNotification`](didchangenotification.md) for registered observers.

## See Also

### Setting the value for a key

- [`set(_:forKey:)`](set(__forkey_)-3nn5m~933eaa.md) — Sets the value of the specified key to a Boolean value.
- [`set(_:forKey:)`](set(__forkey_)-3v852~e659c9.md) — Sets the value of the specified key to an integer.
- [`set(_:forKey:)`](set(__forkey_)-1t5ec~b7328e.md) — Sets the value of the specified key to a floating-point number.
- [`set(_:forKey:)`](set(__forkey_)-2w22f~636ed7.md) — Sets the value of the specified key to a double.
- [`set(_:forKey:)`](set(__forkey_)-8ab6d~74b133.md) — Sets the value of the specified key to a property list object.
