//! Short field notes, letters, solved scenes and the pictures on the cards.
use crate::City::{self, *};

pub struct Place {
    pub road: &'static str,
    pub letter: &'static str,
    pub solved: &'static str,
    pub picture: &'static str,
    pub approach: &'static str,
    pub feature: &'static str,
}

impl City {
    pub fn card(self) -> &'static str {
        self.place().picture
    }
    pub fn place(self) -> Place {
        let (road,letter,solved,picture,approach,feature)=match self {
            Auckland=>(
                "The bike rolls along the waterfront. A ferry passes on your left. Maia's letter is tied to a blue gate.",
                "Dear Santa, Grandpa spends all day in the back garden. He never hears us arrive. We always use the little gate. Could you help? Love, Maia.",
                "Grandpa hugs the whole family at once. Maia slips you a spare bell.",
                "Red pōhutukawa flowers cover the path. A brass bell hangs on a blue garden gate.",
                "The Sky Tower rises above the harbour. A small crowd has gathered by the gate.",
                "Maia's garden gate"),
            Wellington=>(
                "A red cable car climbs above Lambton Quay. The wind takes the top sheet off the carol singers' stand. You catch it in your sleeve.",
                "Santa, our last cable car is taking the choir home. The wind will rip the paper if we tie it by one corner. We need both hands for the ukuleles. Tui.",
                "The page stays flat against the glass. By the first bend even the driver is singing. Tui folds you a tiny red cable car.",
                "A cable car with windows full of music climbs through the trees to Kelburn.",
                "Follow the harbour round to the bright red cable car on the hill.",
                "Tui's cable car choir"),
            Sydney=>(
                "On the harbour steps, a carol concert is breaking up. A little ferry toots twice. Someone runs along the jetty waving a tea towel.",
                "Dear Santa, Mum is working the last ferry. Her Christmas pavlova has to cross the harbour. Cream goes on the meringue, then passion fruit. Keep it level! Jack.",
                "Jack's mum cuts the first slice for the deckhand. A dab of cream on the wheel marks her turn for home.",
                "White sails of the Opera House against a peach sky. A ferry draws a line under the Harbour Bridge.",
                "The Harbour Bridge is straight ahead. A ferry clears the landing pier at Circular Quay.",
                "The last ferry"),
            Tokyo=>(
                "Winter lights run down the zelkova trees. In a bakery window a cardboard train circles a strawberry Christmas cake.",
                "Santa, the tiny train carries cakes to the window. The flat must be at the top, above the bakery. Can you stop the lift there? My brother's watching. Aki.",
                "The doors part. A small face appears level with a strawberry. The train makes one extra circuit for him.",
                "A red lattice tower behind the winter lights. Three strawberries ride a silver train.",
                "Tokyo Tower is lit in red and white. The bakery roof is clear.",
                "Aki's cake railway"),
            Manila=>(
                "A lantern maker strings parols across the lane. Under the stars, the first batch of bibingka comes off the coals.",
                "Kuya Santa, Dad is coming home from the ship. He knows our parol. Light both outer stars. Leave the centre dark so he can see us waving. Luz.",
                "Two stars shine against the lane. A suitcase bumps over the kerb. Luz and her father meet in the dark space between them.",
                "Two bright paper stars frame a family in a doorway. A ship is anchored in the bay.",
                "A line of star lanterns leads from Manila Bay to a courtyard.",
                "Luz's lanterns"),
            Istanbul=>(
                "A ferry churns across the Bosphorus. Steam rises from tulip glasses. A family is carrying a tray of Christmas biscuits home from church.",
                "Dear Santa, my cousins are across the water. These biscuits are for them. We need a covered crossing from Europe to Asia. There's a blanket under the tray. Eleni.",
                "The last crumb reaches Kadıköy dry. A cousin draws a little ferry in the steam on the window.",
                "A white ferry threads the lights of two continents. Gulls wheel above the domes.",
                "The two shores of the Bosphorus narrow ahead. The quay is to your right.",
                "Eleni's midnight crossing"),
            Vienna=>(
                "Market stalls are closing under a spire. A man in a blue apron is trying to turn a wooden carousel with a pencil.",
                "Dear Nicholas, I still have the little carousel you left on my sill. Three notes wind it. The high note calls, the low replies and the middle brings the horses home. Otto.",
                "The horses rise. Otto turns one over. Under the saddle, in your own handwriting, it says, For the boy who makes things move.",
                "A wooden horse reflected in a shop window. Behind it, the tiled roof of St Stephen's.",
                "Beyond the cathedral's patterned roof, the last market light is on.",
                "Otto's carousel"),
            London=>(
                "Under the lights of Regent Street, paper crowns blow past a red postbox. A postal worker holds two torn halves of a cracker.",
                "Santa, my brother and I always pull a cracker by phone. We lost the end of the joke. What does a snowman eat for breakfast? Please send the punchline to his night shift. Bea.",
                "The phone crackles. For a dreadful second nobody laughs. Then every nurse on the ward groans in unison. Bea bows.",
                "A red bus passes a clock tower. A gold paper crown sits on the driver's mirror.",
                "The Thames bends past Westminster. Land beside the postbox.",
                "Bea's Christmas cracker"),
            NewYork=>(
                "The big tree at Rockefeller Center is still lit. A building super is hanging stockings at the service entrance.",
                "Santa, our doorman never gets to see the tree. We're making him one with the lobby lights. Light the point and the wide base. Leave the trunk off. Sam.",
                "The glass doors slide apart. From the desk the two banks of bulbs make a perfect fir. The doorman hangs his stocking on top.",
                "The stepped crown of a skyscraper above a fir made from lobby windows.",
                "A line of yellow cabs turns away from the rink. There's room by the tree.",
                "A tree for the doorman"),
            Montreal=>(
                "Snow squeaks on the steps of a stone duplex. The réveillon table reaches right into the hall. One place is still set.",
                "Père Noël, our neighbour is on snowplough duty. Pack his tourtière for the cab. Put the trivet down first. The pie goes on it. Then tuck the quilt round the tin. Jo.",
                "The plough stops. A mitten makes a heart in the frosted glass. Jo puts another slice aside for the return run.",
                "A curled iron staircase wears a white cap. A snowplough leaves a heart in the street.",
                "Look for the twin towers of Notre-Dame beside the old port.",
                "Jo's réveillon"),
            Vancouver=>(
                "A float of decorated boats rounds the seawall. A lighthouse keeper is holding an old pair of binoculars together with a ribbon.",
                "Santa, our youngest skipper has lost the carol ships in the mist. Set my shore signal to the channel halfway between one and five. I'll talk her in. Nell.",
                "A little launch noses out of the mist. Nell unties the ribbon from her binoculars and knots it round the skipper's wrist.",
                "Lights on a flotilla under the green span of Lions Gate Bridge. The smallest boat leads.",
                "The North Shore mountains are behind the harbour lights. Follow the seawall.",
                "Nell's carol ships"),
Nairobi => ("The lift opens on a Nairobi apartment roof. In the courtyard below, Amina's aunt sets out enamel mugs beside a cooling pot of chai.", "Santa, the battery can run one circuit. Please keep the courtyard kitchen lit. I set a mirror where it catches the kitchen lamp. Aim the spare light into the roof lantern before we carry the tea out. Amina.", "The mirror sends a stripe of light from the kitchen lamp into the roof lantern. The kitchen stays lit, and Amina saves you a chair beside the aunties.", "An orange roof lantern, a bright courtyard and a row of blue enamel mugs.", "Approach above the jacaranda-lined street. Amina is waving from the flat roof.", "Amina's roof and courtyard"),
CapeTown => ("A band of cloud spills over Table Mountain. Below it, Jules sends an empty wooden carriage rattling between two backyard poles.", "Santa, my parcel is in our toy cableway. Auntie lives downhill. Lower the brake before you release the catch, then let it roll. Her lemon biscuits won't survive a free fall. Jules.", "The little carriage creeps into Auntie's yard. She sends it back uphill with two biscuits, tied down this time.", "A wooden cable car crosses a backyard under Table Mountain's white cloud.", "Line up with the two striped poles below Table Mountain. The small carriage has a red ribbon.", "Jules's parcel cableway"),
Rio => ("Sea air reaches the lane in Rio. Folding chairs are turning to face each other in two apartment blocks. Joana tests a borrowed speaker.", "Papai Noel, Dona Celina is on one balcony and Beto is on the other. They start the song together. Point one speaker toward each building and leave the middle channel off. The baby next door is asleep. Joana.", "Dona Celina sings the first line. Beto answers it straight across the lane. The sleeping baby's father claps with his fingertips.", "A lane of warm balconies with a musician at each end and a single dark window.", "The hills rise behind the balconies. Look for the lane with chairs facing each other.", "Joana's song between buildings"),
BuenosAires => ("At a neighbourhood club, Marisol and her cousin brush red clay off a stack of chairs. A fan lifts the scorecards off a table.", "Papá Noel, our last club shift shares supper when the caretaker comes in. One plate is for Rosa, who has come from work. Put hers where the fan won't dry it. Then use the blue ribbon to mark her chair. Marisol.", "Rosa pulls the ribbon off the chair and ties it round her wrist. Someone in the kitchen calls her to the table with a spoon on a saucepan.", "A blue ribbon on a wooden club chair beside an open courtyard door.", "Fly in over the Río de la Plata, then follow the open courtyard lights to the club.", "Marisol's midnight club"),
            Reykjavik=>(
                "The last bookshop on the hill still has a light on. In the courtyard, neighbours trade books to read on Christmas Eve.",
                "Dear Santa, Gran's book is printed but unbound. Fold the pages, stitch them at the spine and put on the cover last. She promised to read us the first chapter. Sól.",
                "Gran opens the book under a reading lamp. A folded map of the northern lights slips out. It has your bike on it.",
                "A stepped church towers over painted roofs. A green arc brightens the snow on the mountains.",
                "An avenue of painted roofs leads up to the church on the hill.",
                "The Christmas book exchange"),
            Honolulu=>(
                "Past the palms of Honolulu Hale, a radio sits on a folding chair. Christmas lunch is laid out under a canopy. Someone has saved you a seat.",
                "Dear Santa, my cousins have been tracking you all night. We want to call the first house you visited. Please play the home signal. Gate, bell, then the sound of everyone coming in. Kai.",
                "A gate clicks on the radio. Grandpa answers before the bell stops. All the way back in Auckland, Maia shouts, It works!",
                "A string of lights between two palms, a full table and one pair of enormous black boots in the sand.",
                "Diamond Head stands out against the sky. Circle in over the palms.",
                "Kai's Christmas broadcast"),
        };
        Place {
            road,
            letter,
            solved,
            picture,
            approach,
            feature,
        }
    }
    pub fn airspace(self, from: City) -> &'static str {
        match (from,self) {
            (_,Auckland)=>"West over the Pacific. The date changes as you cross the International Date Line. Maia has left the gate open.",
            (_,Wellington)=>"South over the North Island. A thread of road winds between the hills.",
            (_,Sydney)=>"Over the Tasman Sea. The Southern Cross is out. Sydney is ahead.",
            (_,Tokyo)=>"North over the Coral Sea. The Great Barrier Reef trails away to port.",
            (Tokyo,Manila)=>"Southwest along a string of islands. Fishing boats mark the edge of the Philippine Sea.",
            (_,Manila)=>"The coastline gives way to mangroves, then islands and the lights of ships.",
            (_,Istanbul)=>"West across Asia. The mountains give way to a long stretch of dark water.",
            (_,Vienna)=>"The Black Sea falls behind. Follow the Danube upstream through a belt of cloud.",
            (_,London)=>"You leave the continent behind. A necklace of lights marks the English coast.",
            (_,Nairobi)=>"Pip. West past the Indian Ocean to Nairobi, Kenya. This route takes us through Cape Town, Rio and Buenos Aires before Honolulu.",
            (_,CapeTown)=>"Pip. South towards Cape Town, South Africa. Table Mountain is on the far side of the bay.",
            (_,Rio)=>"Pip. Across the South Atlantic to Rio de Janeiro, Brazil. Watch for the hills where the bay bends.",
            (_,BuenosAires)=>"Pip. Down the east coast to Buenos Aires, Argentina. The wide water below is the Río de la Plata.",
            (_,Reykjavik)=>"The runners catch a second current above the clouds. Green ribbons rise over the North Atlantic.",
            (_,NewYork)|(_,Montreal)=>"Over the North Atlantic. An airliner passes far below, bound for Christmas morning.",
            (_,Vancouver)=>"The lights of the plains give way to the Rockies. Snow catches on the runners.",
            (_,Honolulu)=>"The Pacific fills the horizon. Ahead, a chain of islands breaks the swell.",
        }
    }
}
