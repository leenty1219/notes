---
title: "groupExperienceCoordinator"
path: /documentation/avkit/avplayerviewcontroller/groupexperiencecoordinator
url: https://developer.apple.com/documentation/avkit/avplayerviewcontroller/groupexperiencecoordinator
kind: property
module: AVKit
platforms: "visionOS 2.0+"
---

# groupExperienceCoordinator

*Instance Property*

The group experience coordinator for this view controller.

**Availability:** visionOS 2.0+

```swift
var groupExperienceCoordinator: AVGroupExperienceCoordinator { get }
```

## Discussion

Use this property to coordinate a group experience among participating view controllers.

## See Also

### Configuring the visionOS player UI

- [`infoViewActions`](infoviewactions.md) — An array of actions to present in the Info content view.
- [`customInfoViewControllers`](custominfoviewcontrollers.md) — An array of view controllers to display as content tabs in the player user interface.
- [`contextualActions`](contextualactions.md) — An array of action controls to present contextually during playback.
- [`contextualActionsInfoView`](contextualactionsinfoview.md) — A view the system shows adjacent to the contextual actions that’s suitable for showing related information.
- [`contextualActionsPreviewImage`](contextualactionspreviewimage.md) — An image to show alongside the contextual actions.
- [`requiresMonoscopicViewingMode`](requiresmonoscopicviewingmode.md) — A Boolean value that indicates whether to permit playback of 2D video content only.
- [`experienceController`](experiencecontroller.md) — The experience controller for this view controller.
- [`viewport`](viewport.md) — A configuration object that manages viewport settings for different presentation modes.
- [`AVViewport`](../avviewport.md) — An object that provides configuration options for how the player displays content in different viewing contexts.
