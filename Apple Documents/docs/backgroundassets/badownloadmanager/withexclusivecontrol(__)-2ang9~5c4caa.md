---
title: "withExclusiveControl(_:)"
path: /documentation/backgroundassets/badownloadmanager/withexclusivecontrol(_:)-2ang9
url: https://developer.apple.com/documentation/backgroundassets/badownloadmanager/withexclusivecontrol(_:)-2ang9
kind: method
module: Background Assets
platforms: "iOS 16.1+ (deprecated 27.0), iPadOS 16.1+ (deprecated 27.0), Mac Catalyst 16.1+ (deprecated 27.0), macOS 13.0+ (deprecated 27.0), tvOS 18.4+ (deprecated 27.0), visionOS 2.4+ (deprecated 27.0)"
---

# withExclusiveControl(_:)

*Instance Method*

**Availability:** iOS 16.1+ (deprecated 27.0), iPadOS 16.1+ (deprecated 27.0), Mac Catalyst 16.1+ (deprecated 27.0), macOS 13.0+ (deprecated 27.0), tvOS 18.4+ (deprecated 27.0), visionOS 2.4+ (deprecated 27.0)

```swift
func withExclusiveControl(_ performHandler: @escaping (Bool, (any Error)?) -> Void)
```

## Parameters

- `performHandler`: A block that will be executed once exclusive control is acquired. If an error is non-nil then a problem occurred acquiring exclusive access.

## Discussion

Acquires exclusive access to the BADownloadManager across the app and application extension.

Acquires exclusive access to the BADownloadManager across the app and application extension. This ensures that your extension and app do not perform operations at the same time. Both the extension and app must use this API to ensure exclusive access.
