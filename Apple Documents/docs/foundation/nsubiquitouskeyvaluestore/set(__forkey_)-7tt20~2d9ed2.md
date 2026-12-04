---
title: "set(_:forKey:)"
path: /documentation/foundation/nsubiquitouskeyvaluestore/set(_:forkey:)-7tt20
url: https://developer.apple.com/documentation/foundation/nsubiquitouskeyvaluestore/set(_:forkey:)-7tt20
kind: method
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 9.0+"
---

# set(_:forKey:)

*Instance Method*

Sets the value of the specified key to a 64-bit integer value.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 9.0+

```swift
func set(_ value: Int64, forKey aKey: String)
```

## Parameters

- `value`: The integer value to save to the iCloud key-value store.
- `aKey`: The key to associate with the value.

## Discussion

This method places the integer value in an [`NSNumber`](../nsnumber.md) type before writing the key and value to the store.

## See Also

### Setting values

- [`set(_:forKey:)`](set(__forkey_)-8o8mq~5e11c9.md) — Sets the value of the specified key to a Boolean value.
- [`set(_:forKey:)`](set(__forkey_)-1xml0~242f07.md) — Sets the value of the specified key to a double value.
- [`set(_:forKey:)`](set(__forkey_)-2rlp~4f4c15.md) — Sets the value of the specified key to a string value.
- [`set(_:forKey:)`](set(__forkey_)-3ga7z~14ccdb.md) — Sets the value of the specified key to a data object.
- [`set(_:forKey:)`](set(__forkey_)-9e3de~fb19e1.md) — Sets the value of the specified key to a property list object.
- [`set(_:forKey:)`](set(__forkey_)-40a8f~7ae771.md) — Sets the value of the specified key to an array of property list objects.
- [`set(_:forKey:)`](set(__forkey_)-9vmlm~c57c92.md) — Sets the value of the specified key to a dictionary of property list objects.
