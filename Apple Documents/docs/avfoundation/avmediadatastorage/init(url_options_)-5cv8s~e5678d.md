---
title: "init(url:options:)"
path: /documentation/avfoundation/avmediadatastorage/init(url:options:)-5cv8s
url: https://developer.apple.com/documentation/avfoundation/avmediadatastorage/init(url:options:)-5cv8s
kind: init
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# init(url:options:)

*Initializer*

Creates a media data storage object associated with a file URL.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```swift
init(url URL: URL, options: [String : Any]? = nil)
```

## Parameters

- `URL`: The URL specifying where sample data added to a movie or track is written.
- `options`: A dictionary object containing keys for specifying initialization options. No keys are currently defined.

## Return Value

An `AVMediaDataStorage` object.
