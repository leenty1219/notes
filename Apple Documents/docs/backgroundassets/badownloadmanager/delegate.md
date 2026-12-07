---
title: "delegate"
path: /documentation/backgroundassets/badownloadmanager/delegate
url: https://developer.apple.com/documentation/backgroundassets/badownloadmanager/delegate
kind: property
module: Background Assets
platforms: "iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+"
---

# delegate

*Instance Property*

The download manager’s delegate.

**Availability:** iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+

```swift
weak var delegate: (any BADownloadManagerDelegate)? { get set }
```

## See Also

### Monitoring downloads

- [`BADownloadManagerDelegate`](../badownloadmanagerdelegate.md) — An interface for reacting to asset download events and processing concluded downloads.
