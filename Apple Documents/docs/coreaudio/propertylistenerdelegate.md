---
title: "PropertyListenerDelegate"
path: /documentation/coreaudio/propertylistenerdelegate
url: https://developer.apple.com/documentation/coreaudio/propertylistenerdelegate
kind: protocol
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# PropertyListenerDelegate

*Protocol*

A delegate protocol for receiving notifications when properties registered with AudioHardwareObject.addPropertyListener change.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
protocol PropertyListenerDelegate
```

## Topics

### Instance Methods

- [`propertiesChanged(properties:)`](propertylistenerdelegate/propertieschanged(properties_)~0f4ffa.md) — Called when registered properties change.
