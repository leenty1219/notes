---
title: "init(resource:)"
path: /documentation/foundation/url/init(resource:)
url: https://developer.apple.com/documentation/foundation/url/init(resource:)
kind: init
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(resource:)

*Initializer*

Creates a URL from a resource.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
init?(resource: URLResource)
```

## Parameters

- `resource`: A [`URLResource`](../urlresource.md) that provides a reference to a resource in a given bundle.

## Discussion

Use this initializer to resolve [`URLResource`](../urlresource.md) instances, possibly received from other processes, into [`URL`](../url.md) instances.
