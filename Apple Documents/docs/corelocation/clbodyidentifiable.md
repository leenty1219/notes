---
title: "CLBodyIdentifiable"
path: /documentation/corelocation/clbodyidentifiable
url: https://developer.apple.com/documentation/corelocation/clbodyidentifiable
kind: protocol
module: Core Location
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# CLBodyIdentifiable

*Protocol*

A type that identifies a physical body or view for heading calculations.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
protocol CLBodyIdentifiable : NSObjectProtocol
```

## Overview

Adopt this protocol to identify a custom body, or pass a conforming view, such as a [`UIKit`](../uikit.md) [`UIView`](../uikit/uiview.md), to associate heading updates with your app’s user interface. When you set [`headingBody`](cllocationmanager/headingbody.md) to an object conforming to [`CLBodyIdentifiable`](clbodyidentifiable.md), Core Location calculates compass heading relative to that view rather than the device’s physical orientation.

Passing a view to [`headingBody`](cllocationmanager/headingbody.md) lets your app receive heading data that aligns with your user interface during orientation changes, when running in Stage Manager or Split View on iPad or iPhone Duo.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Compass headings

- [Getting heading and course information](getting-heading-and-course-information.md) — Use a device’s orientation and course information for navigation.
- [`CLHeading`](clheading.md) — The orientation of the user’s device, relative to true or magnetic north.
