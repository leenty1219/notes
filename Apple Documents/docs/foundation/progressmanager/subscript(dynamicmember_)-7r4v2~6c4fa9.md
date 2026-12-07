---
title: "subscript(dynamicMember:)"
path: /documentation/foundation/progressmanager/subscript(dynamicmember:)-7r4v2
url: https://developer.apple.com/documentation/foundation/progressmanager/subscript(dynamicmember:)-7r4v2
kind: subscript
module: Foundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# subscript(dynamicMember:)

*Instance Subscript*

Gets or sets custom URL properties.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
final subscript<P>(dynamicMember key: KeyPath<ProgressManager.Properties, P.Type>) -> URL? where P : ProgressManager.Property, P.Summary == [URL?], P.Value == URL? { get set }
```

## Parameters

- `key`: A key path to the custom URL property type.

## Overview

This subscript provides read-write access to custom progress properties where the value type is `URL?` and the summary type is `[URL?]`. If the property has not been set, the getter returns the property’s default value.
