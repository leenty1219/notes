---
title: "removeObserver(_:)"
path: /documentation/localauthentication/laenvironment/removeobserver(_:)
url: https://developer.apple.com/documentation/localauthentication/laenvironment/removeobserver(_:)
kind: method
module: Local Authentication
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+, watchOS 11.0+"
---

# removeObserver(_:)

*Instance Method*

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+, watchOS 11.0+

```swift
func removeObserver(_ observer: any LAEnvironment.Observer)
```

## Discussion

Removes the previously registered observer.

If the observer is deallocated, it will be removed automatically.
