---
title: "init(dataItem:)"
path: /documentation/foundation/filehandle/readcompletionmessage/init(dataitem:)
url: https://developer.apple.com/documentation/foundation/filehandle/readcompletionmessage/init(dataitem:)
kind: init
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init(dataItem:)

*Initializer*

Creates a message that indicates a file handle read data.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
init(dataItem: Result<Data, POSIXError>)
```

## Parameters

- `dataItem`: A result instance that contains either the data read or an error.
