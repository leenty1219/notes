---
title: "MKAnnotationCalloutInfoDidChangeNotification"
path: /documentation/mapkit/mkannotationcalloutinfodidchangenotification
url: https://developer.apple.com/documentation/mapkit/mkannotationcalloutinfodidchangenotification
kind: var
module: MapKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# MKAnnotationCalloutInfoDidChangeNotification

*Global Variable*

A property to observe to determine when the title or subtitle information of an annotation object changes.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```occ
extern NSString * const MKAnnotationCalloutInfoDidChangeNotification;
```

## Discussion

This notification supports legacy applications and is no longer necessary. MapKit tracks changes to the title and subtitle of an annotation using KVO notifications.
