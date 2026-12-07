---
title: "init(contentsOfFile:)"
path: /documentation/foundation/characterset/init(contentsoffile:)
url: https://developer.apple.com/documentation/foundation/characterset/init(contentsoffile:)
kind: init
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(contentsOfFile:)

*Initializer*

Initialize with the contents of a file.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init?(contentsOfFile file: String)
```

## Parameters

- `file`: The file to read.

## Discussion

Returns `nil` if there was an error reading the file.
