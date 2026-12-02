use maud::{html, Markup};

use crate::Post;

pub(crate) fn post() -> Post {
    let body_html = body().into_string();
    let minutes = (body_html.split_whitespace().count() / 200).max(1);

    Post {
        slug: "uganda-refugee-camps-and-settlements-history".to_string(),
        title: "Uganda's Refugee Camps and Settlements: A History of Protection, Displacement and New Beginnings".to_string(),
        date: "2026-12-02".to_string(),
        place: "Uganda, East Africa".to_string(),
        author: "Gai Bur Alier".to_string(),
        summary: "Explore Uganda's settlement-based refugee approach, from Nakivale and Bidi Bidi to Adjumani, Rhino Camp and newer settlements for displaced families.".to_string(),
        image: "/static/images/uganda-refugee-settlements.svg".to_string(),
        image_alt: "Illustration of a refugee settlement in Uganda at dusk, with homes, a water tank, trees and people walking along a path.".to_string(),
        image_caption: "An illustrated view of a refugee settlement in Uganda. Illustration: Between Homes.".to_string(),
        featured: true,
        body_html,
        minutes,
        comment_count: 7500,
    }
}

fn body() -> Markup {
    html! {
        p {
            "Uganda is one of Africa's major refugee-hosting countries. For many decades, it has welcomed people escaping war, political violence, insecurity and persecution in neighbouring countries."
        }
        p {
            "More than 1.7 million refugees from South Sudan, the Democratic Republic of Congo (DRC), Rwanda, Burundi, Somalia and other countries have found protection in Uganda."
        }
        p {
            "Unlike some countries that primarily organise refugees into closed camps, Uganda has developed a settlement-based refugee approach. This model allows refugees, under the applicable policies and available resources, to access land, establish businesses, attend schools and participate in the local economy."
        }
        p {
            "This blog explores how Uganda's refugee settlements began, how they have developed, and the role played by the Ugandan Government and the United Nations."
        }

        h2 { "How did Uganda become a refugee-hosting country?" }
        p {
            "Uganda has a long history of receiving refugees from neighbouring countries."
        }
        p {
            "Its refugee-hosting history goes back to the Second World War, when Uganda hosted Polish refugees who had been displaced by the conflict."
        }
        p {
            "During the 1960s, Uganda established additional refugee settlements, including Kyangwali. Nakivale, in southwestern Uganda, was established in 1958 and is one of the oldest refugee settlements in Africa."
        }
        p {
            "Over the years, political instability and conflicts in the Great Lakes region and East Africa increased the number of people seeking protection in Uganda."
        }
        p {
            "The country's approach developed around the idea that refugees should have opportunities to live and work within designated settlements rather than remain completely isolated from surrounding communities."
        }
        p {
            "Today, the Office of the Prime Minister (OPM) and the United Nations High Commissioner for Refugees (UNHCR) are central to refugee management and protection in Uganda. District governments, the World Food Programme and many local and international organisations also deliver services."
        }
        p {
            "Uganda's current framework is set out in the Refugees Act 2006 and the Refugee Regulations 2010. The law provides for work, education, health services and freedom of movement, although access in practice depends on funding, land and the capacity of local services."
        }

        h2 { "Nakivale: One of Africa's oldest refugee settlements" }
        p {
            strong { "Location:" }
            " Isingiro District, southwestern Uganda."
        }
        p {
            "Nakivale is one of the oldest continuously operating refugee settlements in Africa."
        }
        p {
            "It was established in "
            strong { "1958" }
            " and officially recognised as a refugee settlement in "
            strong { "1960" }
            "."
        }
        p {
            "Initially, it provided protection to people fleeing violence in Rwanda. Over the years, it welcomed refugees from the Democratic Republic of Congo, Burundi, Somalia, Ethiopia and other countries."
        }
        p {
            "Nakivale is particularly important because it demonstrates how a refugee settlement can develop into a community where people live, farm, trade, study and raise families."
        }
        p {
            "Its history also demonstrates that refugee displacement can last for generations."
        }

        h2 { "Watch: Life inside Nakivale Refugee Settlement" }
        p {
            "This video, published in August 2024 by Joel Obertan, offers a closer look at Nakivale, its communities and everyday life."
        }
        figure class="video-card" {
            div class="video-embed" {
                iframe
                    src="https://www.youtube-nocookie.com/embed/Q6SPaOxQ180"
                    title="Life inside Uganda's biggest refugee camp — Nakivale Refugee Settlement"
                    loading="lazy"
                    allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture; web-share"
                    referrerpolicy="strict-origin-when-cross-origin"
                    allowfullscreen {}
            }
            figcaption {
                strong { "Life inside Uganda's biggest refugee camp — Nakivale Refugee Settlement" }
                " — Joel Obertan, August 2024. A closer look at the settlement, its communities and everyday life."
            }
        }

        h2 { "Bidi Bidi: One of the world's largest refugee settlements" }
        p {
            strong { "Location:" }
            " Yumbe District, northwestern Uganda."
        }
        p {
            "Bidi Bidi was established in August 2016, after renewed fighting in South Sudan forced tens of thousands of people across the border."
        }
        p {
            "The settlement grew rapidly and became one of the largest refugee settlements in the world. At its peak, it hosted about 285,000 people."
        }
        p {
            "Thousands of families arrived in Uganda, creating an urgent need for shelter, food, clean water, sanitation, education and healthcare."
        }
        p {
            "Many residents came from South Sudan, particularly areas affected by armed conflict and insecurity."
        }
        p {
            "The settlement was divided into zones to help organise humanitarian assistance and community services."
        }
        p {
            "Its establishment represents one of the largest humanitarian responses in Uganda's recent history."
        }

        h2 { "Rhino Camp: A settlement providing protection to displaced families" }
        p {
            strong { "Location:" }
            " Terego District, formerly part of Arua, northwestern Uganda."
        }
        p {
            "Rhino Camp is another important refugee settlement in Uganda. It has hosted refugees from South Sudan and other neighbouring countries."
        }
        p {
            "The settlement has received people escaping conflict, violence and insecurity."
        }
        p {
            "Like other refugee settlements, Rhino Camp depends on cooperation between the Ugandan Government, UNHCR and humanitarian organisations."
        }
        p {
            "Education, healthcare, water, sanitation and livelihood programmes are important parts of the humanitarian response."
        }
        p {
            "For many families, Rhino Camp has become a place to rebuild their lives after leaving their homes."
        }

        h2 { "Adjumani: A major destination for South Sudanese refugees" }
        p {
            strong { "Location:" }
            " Adjumani District, northern Uganda."
        }
        p {
            "Adjumani has played a significant role in Uganda's refugee history, particularly for people escaping conflict in South Sudan."
        }
        p {
            "The district's settlements and surrounding refugee-hosting areas received large numbers of South Sudanese families during the 2013 conflict and subsequent waves of displacement."
        }
        p {
            "Many refugees arrived with limited belongings and required emergency assistance."
        }
        p {
            "Over time, refugee communities established schools, businesses, places of worship and other social structures."
        }
        p {
            "Adjumani also demonstrates the importance of cooperation between refugees and host communities."
        }

        h2 { "Other important refugee settlements in Uganda" }
        p {
            "Uganda has several other settlements that have contributed to the country's refugee response."
        }

        h3 { "Kyangwali Refugee Settlement" }
        p {
            "Located in Kikuube District, western Uganda, Kyangwali has hosted refugees from the Democratic Republic of Congo and other countries."
        }

        h3 { "Rwamwanja Refugee Settlement" }
        p {
            "Located in Kamwenge District, Rwamwanja became an important destination for Congolese refugees."
        }

        h3 { "Kiryandongo Refugee Settlement" }
        p {
            "Located in Kiryandongo District, western Uganda, Kiryandongo has hosted refugees from South Sudan and the DRC."
        }

        h3 { "Palorinya Refugee Settlement" }
        p {
            "Located in Obongi District, northern Uganda, Palorinya received many South Sudanese refugees following the 2016 conflict."
        }

        h3 { "Imvepi Refugee Settlement" }
        p {
            "Located in Terego District, northern Uganda, Imvepi was established in 2017 to accommodate refugees escaping South Sudan."
        }

        h3 { "Palabek Refugee Settlement" }
        p {
            "Located in Lamwo District, Palabek was established in 2017 and hosts people displaced from South Sudan."
        }

        h2 { "Why did so many South Sudanese seek safety in Uganda?" }
        p {
            "South Sudan became independent on 9 July 2011. However, independence did not bring lasting peace."
        }
        p {
            "On 15 December 2013, armed conflict broke out in Juba, creating a major humanitarian emergency."
        }
        p {
            "Another major escalation occurred in July 2016."
        }
        p {
            "Thousands of South Sudanese civilians crossed the border into Uganda in search of safety."
        }
        p {
            "Uganda became an important destination for several reasons:"
        }
        ul {
            li { "It shares a border with South Sudan." }
            li { "It has an established refugee protection system." }
            li { "Its settlement policy provides opportunities for refugees to access land and livelihoods." }
            li { "Refugees can access education and healthcare through government and humanitarian programmes." }
            li { "Many refugees already had family or community connections in Uganda." }
        }
        p {
            "UNHCR's December 2018 statistics recorded "
            strong { "789,099" }
            " South Sudanese refugees in Uganda, making South Sudan the largest country of origin among Uganda's refugee population at that time."
        }

        h2 { "How does Uganda support refugees?" }
        p {
            "Uganda has developed a refugee-hosting approach that focuses on protection, access to services and self-reliance."
        }
        p {
            "Some of the major areas of support include:"
        }
        p {
            strong { "Education:" }
            " Refugee children can attend schools in settlements and surrounding communities."
        }
        p {
            strong { "Healthcare:" }
            " Refugees can access health facilities supported by the government and humanitarian partners."
        }
        p {
            strong { "Agriculture:" }
            " Eligible refugees receive access to plots of land for housing and cultivation under Uganda's settlement model."
        }
        p {
            strong { "Business opportunities:" }
            " Refugees establish small businesses, shops, restaurants, tailoring services and other economic activities."
        }
        p {
            strong { "Protection:" }
            " UNHCR and the Ugandan Government work together to protect refugees against forced return, discrimination and other protection risks."
        }
        p {
            "However, the system faces challenges, including limited funding, land pressure, food shortages, inadequate infrastructure and growing demand for services."
        }

        h2 { "Uganda and Kenya: Two approaches to refugee protection" }
        p {
            "Uganda and Kenya are both important refugee-hosting countries in East Africa, but their approaches have some differences."
        }
        p {
            "Uganda primarily uses a settlement-based model. Refugees may access allocated land under settlement policies, and examples include Nakivale and Bidi Bidi."
        }
        p {
            "Kenya has major designated refugee camps and settlements, including Kakuma and Dadaab. Land access and movement are subject to refugee policies and applicable restrictions."
        }
        p {
            "Both countries cooperate with UNHCR and other humanitarian organisations to provide refugee protection."
        }
        p {
            "The experiences of Kakuma, Dadaab, Nakivale and Bidi Bidi demonstrate the importance of long-term planning for displaced communities."
        }

        h2 { "Uganda's contribution to refugee protection in Africa" }
        p {
            "Uganda's refugee history demonstrates the importance of providing protection and opportunities to people escaping conflict."
        }
        p {
            "From Nakivale, established in 1958, to Bidi Bidi, established in 2016, the country has hosted generations of displaced people."
        }
        p {
            "For South Sudanese refugees, Uganda became a particularly important place of protection following the conflicts of 2013 and 2016."
        }
        p {
            "For Congolese, Burundian, Somali and Rwandan refugees, its settlements have also provided opportunities to rebuild their lives."
        }
        p {
            "However, refugee protection should not end with providing shelter. People need education, healthcare, employment, dignity and opportunities to participate in society."
        }
        p {
            strong {
                "A refugee settlement should not only be a place where people survive. It should also be a place where people have the opportunity to rebuild their future."
            }
        }

        h2 { "Sources and further reading" }
        ol {
            li {
                a href="https://journals.sagepub.com/doi/full/10.1177/2331502420948465" {
                    "History and development of Nakivale Refugee Settlement"
                }
            }
            li {
                a href="https://www.mdpi.com/2072-4292/13/18/3574" {
                    "Research on refugee settlements in Uganda"
                }
            }
            li {
                a href="https://data.unhcr.org/en/documents/download/67595" {
                    "UNHCR Uganda refugee statistics, December 2018"
                }
            }
            li {
                a href="https://data.unhcr.org/en/documents/download/68319" {
                    "UNHCR Uganda refugee statistics, February 2019"
                }
            }
            li {
                a href="https://data.unhcr.org/en/country/uga" {
                    "UNHCR Uganda Operational Data Portal"
                }
            }
        }
        p {
            em {
                "Historical figures in this article are labelled with their reporting dates. They should not be treated as Uganda's current refugee population."
            }
        }
    }
}
