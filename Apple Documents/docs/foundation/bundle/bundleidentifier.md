---
title: "bundleIdentifier"
path: /documentation/foundation/bundle/bundleidentifier
url: https://developer.apple.com/documentation/foundation/bundle/bundleidentifier
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# bundleIdentifier

*Instance Property*

The receiver’s bundle identifier.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var bundleIdentifier: String? { get }
```

## Discussion

The bundle identifier is defined by the `CFBundleIdentifier` key in the bundle’s information property list.

## See Also

### Getting bundle information

- [`bundleURL`](bundleurl.md) — The full URL of the receiver’s bundle directory.
- [`bundlePath`](bundlepath.md) — The full pathname of the receiver’s bundle directory.
- [`infoDictionary`](infodictionary.md) — A dictionary, constructed from the bundle’s `Info.plist` file, that contains information about the receiver.
- [`object(forInfoDictionaryKey:)`](object(forinfodictionarykey_)~599c98.md) — Returns the value associated with the specified key in the receiver’s information property list.
