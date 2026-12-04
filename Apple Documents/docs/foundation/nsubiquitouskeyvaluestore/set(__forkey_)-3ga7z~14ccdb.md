---
title: "set(_:forKey:)"
path: /documentation/foundation/nsubiquitouskeyvaluestore/set(_:forkey:)-3ga7z
url: https://developer.apple.com/documentation/foundation/nsubiquitouskeyvaluestore/set(_:forkey:)-3ga7z
kind: method
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 9.0+"
---

# set(_:forKey:)

*Instance Method*

Sets the value of the specified key to a data object.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 9.0+

```swift
func set(_ aData: Data?, forKey aKey: String)
```

## Parameters

- `aData`: The data object to save to the iCloud key-value store.
- `aKey`: The key to associate with the value.

## Discussion

To store types that aren’t property list objects, archive them to an [`NSData`](../nsdata.md) object first and add that object to the store using this method. Exercise caution when saving custom objects to iCloud. Instances of your app on a person’s other devices must also be able to extract the objects and use them. Design your objects to be portable, and design new versions of your app to support previous versions of your custom types.

## See Also

### Setting values

- [`set(_:forKey:)`](set(__forkey_)-8o8mq~5e11c9.md) — Sets the value of the specified key to a Boolean value.
- [`set(_:forKey:)`](set(__forkey_)-1xml0~242f07.md) — Sets the value of the specified key to a double value.
- [`set(_:forKey:)`](set(__forkey_)-7tt20~2d9ed2.md) — Sets the value of the specified key to a 64-bit integer value.
- [`set(_:forKey:)`](set(__forkey_)-2rlp~4f4c15.md) — Sets the value of the specified key to a string value.
- [`set(_:forKey:)`](set(__forkey_)-9e3de~fb19e1.md) — Sets the value of the specified key to a property list object.
- [`set(_:forKey:)`](set(__forkey_)-40a8f~7ae771.md) — Sets the value of the specified key to an array of property list objects.
- [`set(_:forKey:)`](set(__forkey_)-9vmlm~c57c92.md) — Sets the value of the specified key to a dictionary of property list objects.
