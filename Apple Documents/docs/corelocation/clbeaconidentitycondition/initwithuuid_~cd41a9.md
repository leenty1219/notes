---
title: "initWithUUID:"
path: /documentation/corelocation/clbeaconidentitycondition/initwithuuid:
url: https://developer.apple.com/documentation/corelocation/clbeaconidentitycondition/initwithuuid:
kind: method
module: Core Location
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+"
---

# initWithUUID:

*Instance Method*

Creates a new beacon identity condition with the identifier you specify.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+

```occ
- (instancetype) initWithUUID:(NSUUID *) uuid;
```

## Parameters

- `uuid`: A [`UUID`](uuid.md) to use as the beacon’s identifier.

## See Also

### Creating beacon identity conditions

- [`initWithUUID:major:`](initwithuuid_major_~fe8354.md) — Creates a new beacon identity condition with the identifier and major value you specify.
- [`initWithUUID:major:minor:`](initwithuuid_major_minor_~0592ae.md) — Creates a new beacon identity condition with the identifier, and major and minor values you specify.
