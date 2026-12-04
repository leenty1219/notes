---
title: "SFUniversalLink"
path: /documentation/safariservices/sfuniversallink
url: https://developer.apple.com/documentation/safariservices/sfuniversallink
kind: class
module: Safari Services
platforms: "macOS 10.15+"
---

# SFUniversalLink

*Class*

An object that provides browsers with the ability to discover associations between an app and a website.

**Availability:** macOS 10.15+

```swift
class SFUniversalLink
```

## Overview

Universal links are a bridge between an app and a website that have related content, such as products or services. Typically, clicking a link in a browser takes a person to a website. However, the person may have an app that provides the same content and a better experience.

A web browser uses the `SFUniversalLink` class to discover such applications and provide the person with additional options for interaction beyond the default browser behavior.

In order to use universal links, you need to use the entitlement [`com.apple.developer.associated-domains.applinks.read-write`](../bundleresources/entitlements/com.apple.developer.associated-domains.applinks.read-write.md) with a value of `true`. Before you submit an app with the entitlement to the App Store, you need to get permission to use the entitlement. Request permission at [https://developer.apple.com/contact/request/browser-universal-links-request](https://developer.apple.com/contact/request/browser-universal-links-request).

## Topics

### Initializing a Link

- [`init(webpageURL:)`](sfuniversallink/init(webpageurl_)~13a38d.md) — Creates a universal link object with the URL.

### Configuring Universal Links

- [`applicationURL`](sfuniversallink/applicationurl.md) — The URL to the app that can open this universal link.
- [`isEnabled`](sfuniversallink/isenabled.md) — A flag that indicates whether the universal link is enabled.
- [`webpageURL`](sfuniversallink/webpageurl.md) — The URL specified when initializing the receiver.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Associated domains

- [Supporting associated domains](../xcode/supporting-associated-domains.md) — Connect your app and a website to provide both a native app and a browser experience.
- [`Associated Domains Entitlement`](../bundleresources/entitlements/com.apple.developer.associated-domains.md) — The associated domains for specific services, such as shared web credentials, universal links, and App Clips.
