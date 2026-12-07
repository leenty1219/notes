---
title: "setValidationHandler(_:)"
path: /documentation/coremedia/cmbufferqueue/setvalidationhandler(_:)
url: https://developer.apple.com/documentation/coremedia/cmbufferqueue/setvalidationhandler(_:)
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# setValidationHandler(_:)

*Instance Method*

Sets validation handler for the queue to call before enqueuing buffers.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func setValidationHandler(_ body: @escaping (CMBufferQueue, CMBuffer) throws -> Void)
```
