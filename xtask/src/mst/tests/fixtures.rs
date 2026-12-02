pub(super) const MUSIC_SHEET: &str = "\
mst 1
title \"Fixture Waltz\"
description \"A waltz fixture that only the build tests read.\"
kind music
tags in-game jazz
tempo 120
time 4/4
parts lead keys bass drums
order intro chorus verse chorus verse chorus outro

section intro
lead  | C4:1 | % | % | % |

section chorus
lead  | C4:1 | % | % | % | % |
keys  | C3:1 | % | % | % | % |
bass  | C2:1 | % | % | % | % |
drums | k:1 | % | % | % | % |

section verse
lead  | D4:1 | % | % | % | % |
keys  | D3:1 | % | % | % | % |
bass  | D2:1 | % | % | % | % |
drums | s:1 | % | % | % | % |

section outro
lead  | C4:1 | % | % | % |
";

pub(super) const WIN_SHEET: &str = "\
mst 1
title \"Fixture Fanfare\"
description \"A fanfare fixture that only the build tests read.\"
kind win
tags drums
tempo 120
time 4/4
parts lead keys bass drums fireworks
order intro main_1 main_2 outro

section intro
drums     | s:1 |

section main_1
lead      | C4:1 | % |
keys      | E4:1 | % |
bass      | C3:1 | % |
drums     | k:1 | % |
fireworks | b:1 | % |

section main_2
lead      | G4:1 |
keys      | B4:1 |
bass      | G3:1 |
drums     | k+c:1 |
fireworks | r:1 |

section outro
drums     | k:1 |
";

pub(super) const EFFECT_SHEET: &str = "\
mst 1
title \"Card Pick\"
kind effect
tags board move
tempo 120
parts blip
blip E5:16
";
