//! Original French follow-ups, in the existing question and result windows.
//! Each option has an affinity (0..2) and a native temperament receiving a
//! point, including when the player ultimately gets an original starter.
use super::{Branch, Question};

pub(super) const BRANCHES: [Branch; 5] = [
    Branch {
        base: 537,
        partner: 537,
        kind: 4,
        questions: [
            Question {
                prompt: "Vous jouez à cache-cache.\nUne heure passe dans votre cachette...\nOn vous cherche encore, au moins ?",
                options: [
                    ("Je guette les bruits de pas.", 2, 13),
                    ("JE SUIS LÀ !", 0, 3),
                    ("Encore une petite sieste...", 1, 10),
                ],
            },
            Question {
                prompt: "Un oiseau revient chaque matin\nà votre fenêtre. Aujourd'hui,\nil n'est pas là...",
                options: [
                    ("Il fait la grasse matinée ?", 1, 9),
                    ("Je pars à sa recherche !", 0, 2),
                    ("Tiens, une plume !", 2, 13),
                ],
            },
        ],
        result: "Vous semblez être du genre...[K]\nà ouvrir l'œil ![P]\nVous avez beau avoir l'air de rêver,\nrien ne vous échappe.[P]\nUn pas dans le couloir... Et vous\nsavez déjà qui vient vous voir ![P]\nSeulement, à force de tout observer,\nvous oubliez parfois de dire bonjour.[P]\nAvec un tel sens de l'observation,\nvous serez...[P]",
    },
    Branch {
        base: 540,
        partner: 1140,
        kind: 2,
        questions: [
            Question {
                prompt: "Le courant est coupé en pleine fête !\nIl vous reste une lampe de poche\net un grand mur blanc...",
                options: [
                    ("Je cherche les fusibles.", 1, 1),
                    ("Un jeu d'ombres !", 2, 12),
                    ("Je crie : « Bouh ! »", 0, 4),
                ],
            },
            Question {
                prompt: "Un ami vous confie un secret.\nLe lendemain, il vous demande...\nce que c'était !",
                options: [
                    ("Je lui souffle un indice.", 2, 1),
                    ("Un secret, c'est un secret !", 0, 15),
                    ("Je l'emmène à l'écart.", 1, 6),
                ],
            },
        ],
        result: "Vous semblez être du genre...[K]\nà avoir de la suite dans les idées ![P]\nQuand tout le monde se demande\nquoi faire, vous avez déjà trouvé.[P]\nEt si un ami a un souci, vous savez\nquoi lui dire pour le rassurer.[P]\nMais... Qui a encore passé la nuit\nà chercher une meilleure idée ?[P]\nAvec tant d'imagination et de tact,\nvous serez...[P]",
    },
    Branch {
        base: 543,
        partner: 543,
        kind: 3,
        questions: [
            Question {
                prompt: "Vous entrez dans la salle de classe\net vous glissez devant tout le monde !\nEt maintenant ?",
                options: [
                    ("Qui a ciré le sol ?", 0, 8),
                    ("Vite, à ma place !", 1, 7),
                    ("Hop ! Une pirouette !", 2, 14),
                ],
            },
            Question {
                prompt: "Le bus va partir ! Une énorme flaque\nvous sépare de la porte ouverte...",
                options: [
                    ("Je fais le tour.", 1, 0),
                    ("Un, deux... Je saute !", 2, 7),
                    ("J'attends le suivant.", 0, 10),
                ],
            },
        ],
        result: "Vous semblez être du genre...[K]\nà retomber sur vos pattes ![P]\nMême quand tout va de travers,\nvous trouvez une sortie en un éclair.[P]\nLes autres sont encore à se demander\nce qui vient de se passer...[P]\nEt vous, vous êtes déjà loin !\nPensez à les attendre de temps en temps.[P]\nAvec de tels réflexes,\nvous serez...[P]",
    },
    Branch {
        base: 546,
        partner: 546,
        kind: 13,
        questions: [
            Question {
                prompt: "Il reste une part de gâteau.\nVotre ami n'est pas encore arrivé.\nÇa sent si bon...",
                options: [
                    ("Quel ami ? Miam !", 0, 4),
                    ("Je la lui garde.", 2, 5),
                    ("Je la coupe en deux.", 1, 1),
                ],
            },
            Question {
                prompt: "À vous de chanter en duo !\nMais votre partenaire a le trac.\nImpossible de le faire sortir !",
                options: [
                    ("On chante en coulisse !", 2, 2),
                    ("Je commence en solo.", 0, 0),
                    ("Je lui donne la main.", 1, 5),
                ],
            },
        ],
        result: "Vous semblez être du genre...[K]\nà tenir parole ![P]\nPour un ami, vous iriez au bout\ndu monde, même sous la pluie.[P]\nEt si vous promettez de l'attendre,\nvous ne bougez pas d'un pouce.[P]\nEnfin... Vous avez quand même\nle droit de vous mettre à l'abri ![P]\nUn ami aussi fidèle que vous\nsera...[P]",
    },
    Branch {
        base: 550,
        partner: 1150,
        kind: 16,
        questions: [
            Question {
                prompt: "Le téléphone sonne. On vous prend\npour le directeur de l'école !",
                options: [
                    ("Je prends une grosse voix.", 1, 3),
                    ("Erreur de numéro !", 0, 1),
                    ("Demain, pas d'école !", 2, 4),
                ],
            },
            Question {
                prompt: "Vous préparez une fête surprise.\nL'invité arrive une heure trop tôt !\nIl sonne à la porte...",
                options: [
                    ("Je miaule derrière la porte.", 2, 8),
                    ("Tant pis... SURPRISE !", 0, 14),
                    ("Je l'occupe dehors.", 1, 11),
                ],
            },
        ],
        result: "Vous semblez être du genre...[K]\nà jouer la comédie ![P]\nUn air innocent, un petit sourire...\nVous préparez un mauvais coup ?[P]\nEn fait, vous aimez surtout voir\nvos amis éclater de rire.[P]\nQuand c'est vous qui avez du chagrin,\nvous le cachez un peu trop bien.[P]\nAvec ce don pour les tours de passe-passe,\nvous serez...[P]",
    },
];
