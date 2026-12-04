---
title: "defaultValue(forKey:)"
path: /documentation/quartzcore/caemittercell/defaultvalue(forkey:)
url: https://developer.apple.com/documentation/quartzcore/caemittercell/defaultvalue(forkey:)
kind: method
module: Core Animation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+"
---

# defaultValue(forKey:)

*Type Method*

Returns the default value of the property with the specified key.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+

```swift
class func defaultValue(forKey key: String) -> Any?
```

## Parameters

- `key`: The name of one of the receiver’s properties.

## Return Value

The default value for the named property. Returns `nil` if no default value has been set.

## Discussion

If this method returns `nil` a suitable “zero” default value for the property is provided, based on the declared type of the `key`. For example, if `key` is a `CGSize` object, a size of (0.0,0.0) is returned. For a `CGRect` an empty rectangle is returned. For `CGAffineTransform` and `CATransform3D`, the appropriate identity matrix is returned.

### Special Considerations

If `key` is not a known for property of the class, the result of the method is undefined.

## See Also

### Using Key-Value Coding Extensions

- [`shouldArchiveValue(forKey:)`](shouldarchivevalue(forkey_)~13fc35.md) — Returns a Boolean value indicating whether the value for a given key should be archived.
