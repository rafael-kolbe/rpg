import type { IconType } from 'react-icons'
import {
  GiBlackHoleBolas,
  GiCircle,
  GiDeathSkull,
  GiEclipse,
  GiFire,
  GiGhost,
  GiLava,
  GiLightningTrio,
  GiMoon,
  GiPlasmaBolt,
  GiRock,
  GiSnowflake2,
  GiSprout,
  GiSun,
  GiTornado,
  GiWaterDrop,
} from 'react-icons/gi'

import type { Element } from '../protocol/generated/Element.ts'

/**
 * Each element's drawing (Game Icons, credited in Config → Credits), and
 * one for Neutral.
 */
export const ELEMENT_ICONS: Readonly<Record<Element | 'neutral', IconType>> = {
  fire: GiFire,
  water: GiWaterDrop,
  wind: GiTornado,
  earth: GiRock,
  lava: GiLava,
  ice: GiSnowflake2,
  lightning: GiLightningTrio,
  shadow: GiMoon,
  holy: GiSun,
  dark: GiEclipse,
  ghost: GiGhost,
  life: GiSprout,
  gravity: GiBlackHoleBolas,
  plasma: GiPlasmaBolt,
  death: GiDeathSkull,
  neutral: GiCircle,
}
