---
title: "default()"
path: /documentation/corespotlight/cssearchableindex/default()
url: https://developer.apple.com/documentation/corespotlight/cssearchableindex/default()
kind: method
module: Core Spotlight
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# default()

*Type Method*

Returns the default on-device index.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
class func `default`() -> Self
```

## Return Value

The default on-device index.

## Mentioned in

- [Adding your app’s content to Spotlight indexes](../adding-your-app-s-content-to-spotlight-indexes.md)

## Discussion

The default index doesn’t protect data or support batch updates, so use it only during prototyping or testing your Spotlight features. In your production code, create named indexes using [`init(name:)`](init(name_)~532708.md) or [`init(name:protectionClass:)`](init(name_protectionclass_)~28c89f.md) instead of using this index for your content.

## See Also

### Creating an index

- [`init(name:)`](init(name_)~532708.md) — Returns an on-device index with the specified name.
- [`init(name:protectionClass:)`](init(name_protectionclass_)~28c89f.md) — Returns an on-device index with the specified name and data protection class.
