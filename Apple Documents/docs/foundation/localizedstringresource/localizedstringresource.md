---
title: "localizedStringResource"
path: /documentation/foundation/localizedstringresource/localizedstringresource
url: https://developer.apple.com/documentation/foundation/localizedstringresource/localizedstringresource
kind: property
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# localizedStringResource

*Instance Property*

A resource that helps provide a description of the instance.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
var localizedStringResource: LocalizedStringResource { get }
```

## Discussion

This property implements the [`CustomLocalizedStringResourceConvertible`](../customlocalizedstringresourceconvertible.md) protocol, which allows conforming types to provide a [`LocalizedStringResource`](../localizedstringresource.md) that describes the instance.
