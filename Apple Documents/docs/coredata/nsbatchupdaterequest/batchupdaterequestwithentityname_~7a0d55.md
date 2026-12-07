---
title: "batchUpdateRequestWithEntityName:"
path: /documentation/coredata/nsbatchupdaterequest/batchupdaterequestwithentityname:
url: https://developer.apple.com/documentation/coredata/nsbatchupdaterequest/batchupdaterequestwithentityname:
kind: method
module: Core Data
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# batchUpdateRequestWithEntityName:

*Type Method*

Creates a batch-update request for a named managed entity.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) batchUpdateRequestWithEntityName:(NSString *) entityName;
```

## Parameters

- `entityName`: The name of the managed entity to update data for.

## Return Value

A batch-update request.

## See Also

### Creating a Request

- [`init(entity:)`](init(entity_)~0245d8.md) — Creates a batch-update request for a managed entity.
- [`init(entityName:)`](init(entityname_)~32a55b.md) — Creates a batch-update request for a named managed entity.
