---
title: "setResourceValue(_:forKey:)"
path: /documentation/foundation/nsurl/setresourcevalue(_:forkey:)
url: https://developer.apple.com/documentation/foundation/nsurl/setresourcevalue(_:forkey:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# setResourceValue(_:forKey:)

*Instance Method*

Sets the URL’s resource property for a given key to a given value.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func setResourceValue(_ value: Any?, forKey key: URLResourceKey) throws
```

## Parameters

- `value`: The value for the resource property defined by `key`.
- `key`: The name of one of the URL’s resource properties.

## Mentioned in

- [Using the file system effectively](../using-the-file-system-effectively.md)

## Discussion

This method synchronously writes the new resource value out to disk. Attempts to set a read-only resource property or to set a resource property that is not supported by the resource are ignored and are not considered errors.

If an error occurs, this method returns [`false`](../../swift/false.md) and populates the object pointer referenced by `error` with additional information.

> **Note**
>
>  This method applies only to URLs for file system resources.

> **Handling Errors in Swift**
>
>  In Swift, this method returns `Void` and is marked with the `throws` keyword to indicate that it throws an error in cases of failure.
>
> You call this method in a `try` expression and handle any errors in the `catch` clauses of a `do` statement, as described in [Error Handling](https://docs.swift.org/swift-book/LanguageGuide/ErrorHandling.html) in [The Swift Programming Language](https://docs.swift.org/swift-book/) and `About Imported Cocoa Error Parameters`.

## See Also

### Accessing Resource Values

- [`resourceValues(forKeys:)`](resourcevalues(forkeys_)~816584.md) — Returns the resource values for the properties identified by specified array of keys.
- [`getResourceValue(_:forKey:)`](getresourcevalue(__forkey_)~a91fc1.md) — Returns the value of the resource property for the specified key.
- [`setResourceValues(_:)`](setresourcevalues(__)~c85199.md) — Sets the URL’s resource properties for a given set of keys to a given set of values.
- [`removeAllCachedResourceValues()`](removeallcachedresourcevalues().md) — Removes all cached resource values and temporary resource values from the URL object.
- [`removeCachedResourceValue(forKey:)`](removecachedresourcevalue(forkey_)~ee9db7.md) — Removes the cached resource value identified by a given key from the URL object.
- [`setTemporaryResourceValue(_:forKey:)`](settemporaryresourcevalue(__forkey_)~aa5371.md) — Sets a temporary resource value on the URL object.
- [`URLResourceKey`](../urlresourcekey.md) — Keys that apply to file system URLs.
