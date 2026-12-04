---
title: "bundlePath"
path: /documentation/foundation/bundle/bundlepath
url: https://developer.apple.com/documentation/foundation/bundle/bundlepath
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# bundlePath

*Instance Property*

The full pathname of the receiver’s bundle directory.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var bundlePath: String { get }
```

## See Also

### Getting bundle information

- [`bundleURL`](bundleurl.md) — The full URL of the receiver’s bundle directory.
- [`bundleIdentifier`](bundleidentifier.md) — The receiver’s bundle identifier.
- [`infoDictionary`](infodictionary.md) — A dictionary, constructed from the bundle’s `Info.plist` file, that contains information about the receiver.
- [`object(forInfoDictionaryKey:)`](object(forinfodictionarykey_)~599c98.md) — Returns the value associated with the specified key in the receiver’s information property list.
