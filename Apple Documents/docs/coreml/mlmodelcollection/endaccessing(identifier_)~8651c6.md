---
title: "endAccessing(identifier:)"
path: /documentation/coreml/mlmodelcollection/endaccessing(identifier:)
url: https://developer.apple.com/documentation/coreml/mlmodelcollection/endaccessing(identifier:)
kind: method
module: Core ML
platforms: "iOS 14.0+ (deprecated 17.4), iPadOS 14.0+ (deprecated 17.4), Mac Catalyst 14.0+ (deprecated 17.4), visionOS 1.0+ (deprecated 1.1)"
---

# endAccessing(identifier:)

*Type Method*

Terminates access to a model collection.

**Availability:** iOS 14.0+ (deprecated 17.4), iPadOS 14.0+ (deprecated 17.4), Mac Catalyst 14.0+ (deprecated 17.4), visionOS 1.0+ (deprecated 1.1)

```swift
class func endAccessing(identifier: String) async throws -> Bool
```

## Parameters

- `identifier`: The name of the model collection.

## Discussion

Use this method when your app no longer needs access to a model collection.

**Swift**

```swift
MLModelCollection.endAccessing(identifier: modelCollectionName) { result in
    switch result {
    case .success():
        print("Successfully ended access to `\(modelCollectionName)`.")

    case .failure(let error):
        print("Error ending access to `\(modelCollectionName)`: \(error)")
    }
}
```

**Objective-C**

```objc
[MLModelCollection endAccessingModelCollectionWithIdentifier:modelCollectionName
                                           completionHandler:^(BOOL success,
                                                               NSError * _Nullable error) {
    if (success) {
        NSLog(@"Successfully ended access to `%@`.", modelCollectionName);
    }
    else {
        NSLog(@"Error ending access to `%@`: %@", modelCollectionName, error);
    }
}];
```
