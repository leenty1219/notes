---
title: "CMSimpleQueueGetTypeID()"
path: /documentation/coremedia/cmsimplequeuegettypeid()
url: https://developer.apple.com/documentation/coremedia/cmsimplequeuegettypeid()
kind: func
module: Core Media
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSimpleQueueGetTypeID()

*Function*

Returns the type identifier of sample buffer objects.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMSimpleQueueGetTypeID() -> CFTypeID
```

## Return Value

`CFTypeID` of `CMSimpleQueue` objects.

## Discussion

You can check if a `CFTypeRef` object is a `CMSimpleQueue` object by comparing `CFGetTypeID(object)` with `CMSimpleQueueGetTypeID()`.
