---
title: "showSignificantUpdateAcknowledgment"
path: /documentation/swiftui/environmentvalues/showsignificantupdateacknowledgment
url: https://developer.apple.com/documentation/swiftui/environmentvalues/showsignificantupdateacknowledgment
kind: property
module: SwiftUI
platforms: "iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+"
---

# showSignificantUpdateAcknowledgment

*Instance Property*

Presents a system interface to inform people about significant app changes and request their acknowledgment.

**Availability:** iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+

```swift
var showSignificantUpdateAcknowledgment: SignificantUpdateAction { get }
```

## Discussion

Call this action from a [`Button`](../button.md) or [`onAppear(perform:)`](../view/onappear(perform_)~89f0c9.md) to inform people about significant app changes that require their acknowledgment.
