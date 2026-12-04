---
title: "write(to:)"
path: /documentation/coreml/mlwritable/write(to:)
url: https://developer.apple.com/documentation/coreml/mlwritable/write(to:)
kind: method
module: Core ML
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+"
---

# write(to:)

*Instance Method*

Exports a machine learning file to the file system.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+

```swift
func write(to url: URL) throws
```

## Parameters

- `url`: The location in the file system where the file should be written.
