---
title: "bundleURL"
path: /documentation/foundation/bundle/bundleurl
url: https://developer.apple.com/documentation/foundation/bundle/bundleurl
kind: property
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# bundleURL

*Instance Property*

The full URL of the receiver’s bundle directory.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var bundleURL: URL { get }
```

## See Also

### Getting bundle information

- [`bundlePath`](bundlepath.md) — The full pathname of the receiver’s bundle directory.
- [`bundleIdentifier`](bundleidentifier.md) — The receiver’s bundle identifier.
- [`infoDictionary`](infodictionary.md) — A dictionary, constructed from the bundle’s `Info.plist` file, that contains information about the receiver.
- [`object(forInfoDictionaryKey:)`](object(forinfodictionarykey_)~599c98.md) — Returns the value associated with the specified key in the receiver’s information property list.
