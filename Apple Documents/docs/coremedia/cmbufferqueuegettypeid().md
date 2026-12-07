---
title: "CMBufferQueueGetTypeID()"
path: /documentation/coremedia/cmbufferqueuegettypeid()
url: https://developer.apple.com/documentation/coremedia/cmbufferqueuegettypeid()
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMBufferQueueGetTypeID()

*Function*

Returns the type identifier of buffer queue objects.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMBufferQueueGetTypeID() -> CFTypeID
```

## Return Value

CFTypeID of `CMBufferQueue` objects.

## Discussion

You can check if a `CFTypeRef` object is actually a `CMBufferQueue` by comparing [`CFGetTypeID(_:)`](../corefoundation/cfgettypeid(__)~c919b5.md)(object) with [`CMBufferQueueGetTypeID()`](cmbufferqueuegettypeid().md)().
