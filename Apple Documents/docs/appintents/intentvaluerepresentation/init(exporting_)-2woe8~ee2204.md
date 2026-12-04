---
title: "init(exporting:)"
path: /documentation/appintents/intentvaluerepresentation/init(exporting:)-2woe8
url: https://developer.apple.com/documentation/appintents/intentvaluerepresentation/init(exporting:)-2woe8
kind: init
module: App Intents
platforms: "iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, tvOS 26.4+, visionOS 26.4+, watchOS 26.4+"
---

# init(exporting:)

*Initializer*

Creates a value representation that exports an entity to a system intent value.

**Availability:** iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, tvOS 26.4+, visionOS 26.4+, watchOS 26.4+

```swift
init(exporting: @escaping @Sendable (Item) async throws -> IntentValue)
```

## Parameters

- `exporting`: A closure that converts an entity to a system intent value. This closure is called when the system needs to transfer your entity across process boundaries or export it for use by other apps or system features.

## Discussion

Use this initializer when you only need to export your entity to a system type, without supporting import back into your entity type.

## Example

```swift
struct VenueEntity: AppEntity, Transferable {
    static var transferRepresentation: some TransferRepresentation {
        IntentValueRepresentation(
            exporting: { entity in
                PlaceDescriptor(
                    representations: [
                        .address(entity.address),
                        .coordinate(.init(
                            latitude: entity.latitude,
                            longitude: entity.longitude
                        ))
                    ],
                    commonName: entity.name
                )
            }
        )
    }
}
```
