//! The same job description, live state and repair instructions reach
//! the panel, speech and braille. No pitch, colour or timing is required.
use super::{bench::*, Guide};
use crate::{line, Ctx, Ride};
use Bench::*;

impl Job {
    pub fn label(&self, ctx: &Ctx<Ride>, i: usize) -> String {
        let name = ctx.tr(self.options()[i]);
        let status = match self.bench {
            Counter { parcel: None, sent } if sent & (1 << i) != 0 => "returned",
            Duet { lead: Some(n) } if n as usize == i => "on the record",
            Lantern { sheet: Some(n) } if n as usize == i => "first layer",
            Sled { left } if i < 4 => {
                if left & (1 << i) != 0 {
                    "left basket"
                } else {
                    "right basket"
                }
            }
            _ => return name,
        };
        line(
            ctx,
            "{name}, {state}",
            &[("name", name), ("state", ctx.tr(status))],
        )
    }

    pub fn prompt(&self, ctx: &Ctx<Ride>, guide: Guide, brief: bool) -> String {
        let task = self.task(guide);
        let state = self.describe(ctx, guide);
        let advice = match self.misses {
            0 => String::new(),
            1 => ctx.tr(self.hint(guide)),
            _ => self.suggest(ctx, guide),
        };
        let mut words = Vec::new();
        if !state.is_empty() {
            words.push(state);
        }
        if !task.is_empty()
            && (!brief
                || words.is_empty()
                || matches!(
                    self.bench,
                    Lantern { sheet: Some(_) }
                        | Fleet { boat: Some(_) }
                        | Lift {
                            loaded: true,
                            floor: 2
                        }
                ))
        {
            words.push(ctx.tr(task));
        }
        if !advice.is_empty() {
            words.push(advice);
        }
        words.join(" ")
    }

    fn task(&self, _guide: Guide) -> &'static str {
        match self.bench{
            Southern{city,step}=>crate::southern::return_job(city).clues[usize::from(step)],
            Cart{fitted:false}=>"One edge of the axle is flat. The rest is curved. Which wheel will fit?",
            Cart{..}=>"The wheel turns. Maia has carved two guides. Pick either. Its call will travel with the post.",
            Duet{lead:None}=>"Choose a voice and an instrument. The first recording you keep will lead the duet.",
            Duet{lead:Some(0)}=>"Tui starts the record. Bring in an instrument.",
            Duet{..}=>"The ukulele starts the record. Bring in a voice.",
            Counter{parcel:None,..}=>"Pick an unclaimed item, then give it back to its owner.",
            Counter{..}=>"",
            Railway{..}=>"Put the lamp first, the books second and the cake last. Swap neighbours, then send the train.",
            Lantern{sheet:None}=>"Pick the first sheet. Keep a star with a boat or a fish where the cutouts overlap.",
            Lantern{..}=>"Choose a different sheet. Only the shapes on both sheets will shine.",
            Landing{..}=>"Look for Auntie's spoon stirring tea. The four doors go round the courtyard.",
            Drums{..}=>"Each drum turns from zero to one, two, then zero again. Match the taps and try the handle.",
            Comic{drawn:false}=>"Two acorns go into the soil. Two oaks grow out of the nurse's boots. Which picture goes between?",
            Comic{..}=>"The roots go right through the soles. Bea asks for one more picture. Choose either ending.",
            Lift{loaded:false,..}=>"The lift serves floors 0 to 4. Open the doors at 2 for the puppet.",
            Lift{..}=>"Take the puppet to 3 and open the doors for the show.",
            Sled{..}=>"Move any gift to the other basket. The sled runs when both weigh five.",
            Book{room:0}=>"The book opens into a hall. A warm draught comes under the door. A gull cries above the stair. The key is painted on. Either story will do.",
            Book{room:1}=>"The baker sneezes. White handprints run up the side of a metal tin. Where did the last page go?",
            Book{..}=>"A sailor points to the rolled chart. A blue corner sticks out. Find the last page.",
            Fleet{boat:None}=>"Call a boat to get its reply. Find the one that matches the postmark.",
            Fleet{..}=>"Pass the parcel if the two patterns match. You can try another boat.",
            Mixer{ready:false,..}=>"Share four marks equally. A step towards one microphone takes a mark from the other.",
            Mixer{..}=>"Every word comes through. Would Maia like a quiet reading for two or a chorus? Both are ready.",
        }
    }

    fn describe(&self, ctx: &Ctx<Ride>, guide: Guide) -> String {
        match self.bench {
            Counter { sent, parcel: None } => line(
                ctx,
                "Returned {count} of 3.",
                &[("count", sent.count_ones().to_string())],
            ),
            Counter {
                parcel: Some(p), ..
            } => line(
                ctx,
                "{item}. Who lost this?",
                &[("item", ctx.tr(PARCELS[p as usize]))],
            ),
            Railway { cars } => line(
                ctx,
                "From the engine. {items}.",
                &[("items", cars.map(|n| ctx.tr(CARS[n as usize])).join(", "))],
            ),
            Lantern { sheet: Some(i) } => line(
                ctx,
                "First layer. {shapes}.",
                &[("shapes", ctx.tr(SHEETS[i as usize]))],
            ),
            Landing { door } => ctx.tr(DOORS[door as usize]),
            Drums { beats } => line(
                ctx,
                "Postmark. {signal}. Drums now {first}, then {second}.",
                &[
                    ("signal", ctx.tr(guide.signal())),
                    ("first", beats[0].to_string()),
                    ("second", beats[1].to_string()),
                ],
            ),
            Lift { floor, loaded } => line(
                ctx,
                "Floor {floor}. {cargo}.",
                &[
                    ("floor", floor.to_string()),
                    (
                        "cargo",
                        ctx.tr(if loaded {
                            "Puppet aboard"
                        } else {
                            "Empty lift"
                        }),
                    ),
                ],
            ),
            Sled { left } => line(
                ctx,
                "Left weighs {a}. Right weighs {b}.",
                &[
                    ("a", weight(left).to_string()),
                    ("b", (10 - weight(left)).to_string()),
                ],
            ),
            Fleet { boat: None } => line(
                ctx,
                "Postmark. {signal}.",
                &[("signal", ctx.tr(guide.signal()))],
            ),
            Fleet { boat: Some(i) } => line(
                ctx,
                "Postmark. {signal}. {ship} replies. {answer}.",
                &[
                    ("signal", ctx.tr(guide.signal())),
                    ("ship", ctx.tr(SHIPS[i as usize])),
                    ("answer", ctx.tr(SIGNALS[i as usize].signal())),
                ],
            ),
            Mixer {
                voice,
                ready: false,
            } => line(
                ctx,
                "Reader {a}. Crowd {b}.",
                &[("a", voice.to_string()), ("b", (4 - voice).to_string())],
            ),
            _ => String::new(),
        }
    }

    fn hint(&self, guide: Guide) -> &'static str {
        match self.bench{
            Southern{..}=>"The letter gives the order. The last piece you set is still where you left it.",
            Railway{cars:[0,1,2]}=>"The lamp lights the books and the cream is safe. The train can leave.",
            Landing{door:2}=>"The tea is ready. Leave the toy here.",
            Drums{beats} if beats==guide.rhythm()=>"The drums match. Otto nods towards the handle.",
            Sled{left} if weight(left)==5=>"Both baskets weigh five. The sled is ready.",
            Lift{floor:2,loaded:false} | Lift{floor:3,loaded:true}=>"Right floor. Open the doors.",
            Fleet{boat:Some(n)} if SIGNALS[n as usize]==guide=>"Those taps match. The crew are ready for the parcel.",
            Mixer{voice:2,..}=>"Both microphones are level. Try the broadcast.",
            Cart{..}=>"Maia traces the edge. Look for one straight line and one curve.",
            Duet{lead:None}=>"The wind makes a lovely sound but it can't take a solo.",
            Duet{..}=>"We need two different musicians, Tui and the player on the quay.",
            Counter{parcel:None,..}=>"That one's safely home. Choose something without a returned label.",
            Counter{parcel:Some(0),..}=>"Mum gives a toot each time the ferry comes in.",
            Counter{parcel:Some(1),..}=>"Someone on the steps is singing without the words.",
            Counter{..}=>"A row of knitting needles has fallen silent.",
            Railway{..}=>"Aki turns the light towards the books. They belong between the lamp and the cake.",
            Lantern{..}=>"Luz points to the paper with two sea pictures. Pair it with either of the others.",
            Landing{..}=>"The sound you want is a light ring against glass.",
            Drums{..}=>"Otto taps one drum at a time. Compare the first number, then the second.",
            Comic{..}=>"Something is growing down into the earth before the branches appear.",
            Lift{..}=>"One hop up and one step down can move you up a single floor. Stay between 0 and 4.",
            Sled{..}=>"Jo puts a heavy parcel beside a light one. Try making two pairs.",
            Book{room:0}=>"The key is a drawing. The door and the stair are real folds in the page.",
            Book{room:1}=>"The handprints are dusty with flour.",
            Book{..}=>"A chart is another word for a map.",
            Fleet{boat:Some(_)}=>"The crew answer with a different rhythm. Compare the taps on either side of the pause.",
            Fleet{..}=>"The three boats answer with different numbers of taps.",
            Mixer{..}=>"Kai gives each microphone a turn. The two numbers should match.",
        }
    }

    /// Recompute a single useful next move after every adjustment, including
    /// moves away from the target. The player can still choose either ending.
    fn suggest(&self, ctx: &Ctx<Ride>, guide: Guide) -> String {
        if matches!(self.bench, Lantern { sheet: Some(0) }) {
            return ctx.tr("Choose either the sheet with the moon or the one with the shell.");
        }
        let i = self.next_hint(guide);
        line(
            ctx,
            "Try {item} next.",
            &[("item", ctx.tr(self.options()[i]))],
        )
    }

    fn next_hint(&self, guide: Guide) -> usize {
        match self.bench {
            Southern { city, step } => crate::southern::return_job(city).order[usize::from(step)],
            Cart { .. } => 1,
            Duet { lead: Some(0) } => 2,
            Duet { .. } => 0,
            Counter { sent, parcel: None } => (!sent).trailing_zeros() as usize,
            Counter {
                parcel: Some(n), ..
            } => usize::from((n + 1) % 3),
            Railway { cars: [0, 1, 2] } => 2,
            Railway { cars } => usize::from(cars[0] < cars[1]),
            Lantern { sheet: Some(0) } => 1,
            Lantern { .. } => 0,
            Landing { door: 2 } => 2,
            Landing { door: 3 } => 1,
            Landing { .. } => 0,
            Drums { beats } => beats
                .iter()
                .zip(guide.rhythm())
                .position(|(a, b)| *a != b)
                .unwrap_or(2),
            Comic { .. } => 0,
            Lift { floor, loaded } => match floor.cmp(&(if loaded { 3 } else { 2 })) {
                std::cmp::Ordering::Less => 0,
                std::cmp::Ordering::Greater => 1,
                std::cmp::Ordering::Equal => 2,
            },
            Sled { left } if weight(left) == 5 => 4,
            Sled { left } => {
                let change = if (left ^ 6).count_ones() < (left ^ 9).count_ones() {
                    left ^ 6
                } else {
                    left ^ 9
                };
                change.trailing_zeros() as usize
            }
            Book { room: 1 } => 1,
            Book { .. } => 0,
            Fleet { boat: None } => SIGNALS.iter().position(|&g| g == guide).unwrap(),
            Fleet { boat: Some(b) } => usize::from(SIGNALS[b as usize] != guide),
            Mixer { ready: true, .. } => 0,
            Mixer { voice, .. } if voice < 2 => 0,
            Mixer { voice: 2, .. } => 2,
            Mixer { .. } => 1,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::geography::WEATHER_CITIES;

    #[test]
    fn every_toy_state_is_valid_and_has_a_finite_way_out() {
        let mut stamps = Vec::new();
        for city in WEATHER_CITIES {
            for guide in [Guide::Bell, Guide::Pony, Guide::Fantail] {
                let mut queue = vec![Job::new(city)];
                let mut visited = Vec::new();
                while let Some(job) = queue.pop() {
                    if visited.contains(&job) {
                        continue;
                    }
                    assert!(job.valid(city), "{city:?}: {job:?}");
                    visited.push(job);
                    // A player can always recover by following one concrete
                    // suggestion at a time, even after experimenting for ages.
                    let mut solve = job;
                    let mut solved = false;
                    for _ in 0..12 {
                        let i = solve.next_hint(guide);
                        assert!(i < solve.options().len());
                        if let Some(stamp) = solve.act(i, guide) {
                            assert_eq!(stamp.city(), city);
                            solved = true;
                            break;
                        }
                    }
                    assert!(solved, "stranded at {job:?} for {guide:?}");
                    for i in 0..job.options().len() {
                        let mut copy = job;
                        if let Some(stamp) = copy.act(i, guide) {
                            assert_eq!(stamp.city(), city);
                            if !stamps.contains(&stamp) {
                                stamps.push(stamp)
                            }
                        } else {
                            queue.push(copy);
                        }
                    }
                }
                assert!(visited.iter().any(|j| j.misses == 2));
            }
        }
        assert_eq!(stamps.len(), 28);
    }
}
