---
title: "didChangeNotification"
path: /documentation/coreml/mlmodelcollection/didchangenotification
url: https://developer.apple.com/documentation/coreml/mlmodelcollection/didchangenotification
kind: property
module: Core ML
platforms: "iOS 14.0+ (deprecated 17.4), iPadOS 14.0+ (deprecated 17.4), Mac Catalyst 14.0+ (deprecated 17.4), visionOS 1.0+ (deprecated 1.1)"
---

# didChangeNotification

*Type Property*

The notification the framework sends when it receives an update to a model collection.

**Availability:** iOS 14.0+ (deprecated 17.4), iPadOS 14.0+ (deprecated 17.4), Mac Catalyst 14.0+ (deprecated 17.4), visionOS 1.0+ (deprecated 1.1)

```swift
class let didChangeNotification: NSNotification.Name
```

## Discussion

Register your app to get notifications when a model collection update is available by calling [`addObserver(forName:object:queue:using:)`](../../foundation/notificationcenter/addobserver(forname_object_queue_using_)~c6de7a.md).

```swift
let center = NotificationCenter.default
var token: NSObjectProtocol?

token = center.addObserver(forName: MLModelCollection.didChangeNotification,
                           object: nil,
                           queue: nil) { [unowned self] note in
    guard let modelCollection = note.object as? MLModelCollection else {
        print("Model Collection notification's object is not a model collection")
        return
    }

    // Use updated model collection ...
    self.receivedUpdatedModelCollection(modelCollection)

    // Clean up notification registration.
    center.removeObserver(token!)
}
```

Typically, you register for model collection notifications when your app needs to use the newest models as soon as the collection is available. Your app can always get the newest model collection by calling [`beginAccessingModelCollectionWithIdentifier:completionHandler:`](beginaccessingmodelcollectionwithidentifier_completionhandler_~fc45fd.md).
