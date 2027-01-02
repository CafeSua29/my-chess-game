//! The shop of a run: what it shows, and (roadmap 67) other wares for a price and gold for a potion.

use chess_core::Rng;

use crate::data::{LootKind, RelicEffect};
use crate::run::{Loot, Run, Stage, Ware, price_of};
use crate::world::World;

/// What the first showing of other wares costs in a shop, and what each further one costs more.
const RESTOCK: u32 = 15;
const RESTOCK_STEP: u32 = 10;
/// A shop buys a potion for this percent of what it sells one for.
const SALE: u32 = 40;

/// What a shop gives for the potion `id`.
pub fn sale_price(world: &World, id: &str) -> u32 {
    price_of(world, &Loot::Potion { id: id.to_string() }) * SALE / 100
}

impl Run {
    /// What a shop shows, drawn with `rng`.
    pub(crate) fn stock(&self, world: &World, rng: &mut Rng) -> Vec<Ware> {
        let mut stock: Vec<Loot> = self.pick_units(world, rng, 3, 0);
        stock.extend(self.pick_relics(world, rng, 2, false));
        stock.extend(self.pick(world, rng, LootKind::Potion, 3, 0));
        stock.extend(self.pick(world, rng, LootKind::Gear, 2, 0));
        // Gold stands in for a relic when none is left: a shop does not sell gold.
        stock.retain(|loot| !matches!(loot, Loot::Gold { .. }));
        stock.extend(self.pick(world, rng, LootKind::Mark, 1, 0));
        // Drawn after all a shop showed before roadmap 67, and before what a relic adds: a shop
        // shows the same wares with that relic as without it, and more.
        stock.extend(self.pick(world, rng, LootKind::Medal, 1, 0));
        let more = self.relic_sum(world, |effect| match effect {
            RelicEffect::ShopWares { count } => u32::from(*count),
            _ => 0,
        });
        for ware in self.pick_spoils(world, rng, more as usize, 0) {
            if !stock.contains(&ware) {
                stock.push(ware);
            }
        }
        stock.push(Loot::Life);
        stock
            .into_iter()
            .map(|loot| Ware {
                price: price_of(world, &loot),
                loot,
                sold: false,
            })
            .collect()
    }

    /// What showing other wares costs in the shop the run stands in; none: it stands in no shop.
    pub fn restock_price(&self, world: &World) -> Option<u32> {
        let Stage::Shop { restocks, .. } = &self.stage else {
            return None;
        };
        let free = self.relic_sum(world, |effect| match effect {
            RelicEffect::Restocks { free } => u32::from(*free),
            _ => 0,
        });
        Some(match u32::from(*restocks).checked_sub(free) {
            Some(paid) => RESTOCK + RESTOCK_STEP * paid,
            None => 0,
        })
    }

    /// The shop shows other wares, for what that costs there by now.
    pub(crate) fn restock(&mut self, world: &World) -> Result<(), String> {
        let price = self
            .restock_price(world)
            .ok_or_else(|| "there is no shop here".to_string())?;
        if self.gold < price {
            return Err(format!("that costs {price} gold, and the run has {}", self.gold));
        }
        self.gold -= price;
        let mut rng = self.rng();
        let fresh = self.stock(world, &mut rng);
        if let Stage::Shop { stock, restocks } = &mut self.stage {
            *stock = fresh;
            *restocks = restocks.saturating_add(1);
        }
        Ok(())
    }

    /// The shop buys the potion carried at `at`.
    pub(crate) fn sell(&mut self, world: &World, at: u32) -> Result<(), String> {
        if !matches!(self.stage, Stage::Shop { .. }) {
            return Err("potions are sold at a shop".to_string());
        }
        let at = at as usize;
        let id = self.potions.get(at).ok_or_else(|| format!("there is no potion {at}"))?;
        let gold = sale_price(world, id);
        self.potions.remove(at);
        self.gold = self.gold.saturating_add(gold);
        self.note(format!("Bán được {gold} vàng."), format!("Sold for {gold} gold."));
        Ok(())
    }
}
