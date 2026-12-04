---
title: "init(name:)"
path: /documentation/corespotlight/cssearchableindex/init(name:)
url: https://developer.apple.com/documentation/corespotlight/cssearchableindex/init(name:)
kind: init
module: Core Spotlight
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# init(name:)

*Initializer*

Returns an on-device index with the specified name.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
init(name: String)
```

## Parameters

- `name`: A name that pertains to your custom organization.

## Return Value

An on-device index.

## Discussion

If you want to use batching or you want to index items in a specific protection class, you need to use your own index (you can’t perform batch updates on the default index).

## See Also

### Creating an index

- [`default()`](default().md) — Returns the default on-device index.
- [`init(name:protectionClass:)`](init(name_protectionclass_)~28c89f.md) — Returns an on-device index with the specified name and data protection class.
