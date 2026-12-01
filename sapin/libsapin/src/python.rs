use std::{error::Error as _, io};

use pyo3::{
    create_exception,
    exceptions::{PyOSError, PyRuntimeError, PyValueError},
    prelude::*,
};

use crate::{Color, Error, LightStrip, Step};

create_exception!(
    sapin,
    SequenceInterrompue,
    PyRuntimeError,
    "Une autre commande a interrompu la séquence."
);

type Couleur = (i64, i64, i64);
type Etape = (i64, Option<Couleur>, i64);

/// Guirlande WS2812B dont les lumières sont numérotées à partir de zéro.
#[pyclass(module = "sapin")]
struct Guirlande {
    guirlande: LightStrip,
}

#[pymethods]
impl Guirlande {
    /// Ouvre le périphérique SPI et éteint les lumières au démarrage.
    #[new]
    fn nouvelle(py: Python<'_>, nombre_lumieres: i64) -> PyResult<Self> {
        let nombre_lumieres =
            usize::try_from(nombre_lumieres).map_err(|_| erreur_python(Error::InvalidLedCount))?;
        if nombre_lumieres == 0 {
            return Err(erreur_python(Error::InvalidLedCount));
        }
        let guirlande = py
            .detach(|| LightStrip::new(nombre_lumieres))
            .map_err(erreur_python)?;
        Ok(Self { guirlande })
    }

    /// Allume la lumière à l’indice donné avec la couleur (rouge, vert, bleu).
    fn allumer(&self, py: Python<'_>, indice: i64, couleur: Couleur) -> PyResult<()> {
        let indice = convertir_indice(indice)?;
        let couleur = convertir_couleur(couleur)?;
        py.detach(|| self.guirlande.turn_on(indice, couleur))
            .map_err(erreur_python)
    }

    /// Éteint la lumière à l’indice donné.
    fn eteindre(&self, py: Python<'_>, indice: i64) -> PyResult<()> {
        let indice = convertir_indice(indice)?;
        py.detach(|| self.guirlande.turn_off(indice))
            .map_err(erreur_python)
    }

    /// Applique la couleur (rouge, vert, bleu) à toutes les lumières.
    fn tout_allumer(&self, py: Python<'_>, couleur: Couleur) -> PyResult<()> {
        let couleur = convertir_couleur(couleur)?;
        py.detach(|| self.guirlande.turn_all_on(couleur))
            .map_err(erreur_python)
    }

    /// Éteint toutes les lumières.
    fn tout_eteindre(&self, py: Python<'_>) -> PyResult<()> {
        py.detach(|| self.guirlande.turn_all_off())
            .map_err(erreur_python)
    }

    /// Joue une suite de triplets (indice, couleur_ou_none, duree_ms).
    ///
    /// Chaque triplet modifie une lumière puis attend la durée indiquée.
    /// Une autre commande valide peut lever SequenceInterrompue.
    fn jouer_sequence(&self, py: Python<'_>, etapes: Vec<Etape>) -> PyResult<()> {
        let etapes = etapes
            .into_iter()
            .map(|(indice, couleur, duree_ms)| {
                Ok(Step {
                    index: convertir_indice(indice)?,
                    color: couleur.map(convertir_couleur).transpose()?,
                    delay_ms: u32::try_from(duree_ms).map_err(|_| {
                        PyValueError::new_err(
                            "La durée doit être comprise entre 0 et 4 294 967 295 ms.",
                        )
                    })?,
                })
            })
            .collect::<PyResult<Vec<_>>>()?;
        py.detach(move || self.guirlande.play_sequence(etapes))
            .map_err(erreur_python)
    }
}

fn convertir_indice(indice: i64) -> PyResult<usize> {
    usize::try_from(indice)
        .map_err(|_| PyValueError::new_err(format!("L’indice {indice} est hors limites.")))
}

fn convertir_couleur((rouge, vert, bleu): Couleur) -> PyResult<Color> {
    let composante = |valeur| {
        u8::try_from(valeur).map_err(|_| {
            PyValueError::new_err(
                "Chaque composante de la couleur doit être comprise entre 0 et 255.",
            )
        })
    };
    Ok([composante(rouge)?, composante(vert)?, composante(bleu)?])
}

fn erreur_python(erreur: Error) -> PyErr {
    match erreur {
        Error::InvalidLedCount => PyValueError::new_err(
            "Le nombre de lumières doit être positif et tenir dans une seule trame SPI.",
        ),
        Error::InvalidIndex(indice) => {
            PyValueError::new_err(format!("L’indice {indice} est hors limites."))
        }
        Error::EmptySequence => {
            PyValueError::new_err("La séquence doit contenir au moins une étape.")
        }
        Error::SequenceInterrupted => {
            SequenceInterrompue::new_err("Une autre commande a interrompu la séquence.")
        }
        Error::WorkerStopped => {
            PyRuntimeError::new_err("Le service de commande des lumières est arrêté.")
        }
        erreur => {
            let code = erreur
                .source()
                .and_then(|cause| cause.downcast_ref::<io::Error>())
                .and_then(io::Error::raw_os_error);
            PyOSError::new_err((
                code,
                "Échec de l’initialisation ou de la commande de la guirlande.",
            ))
        }
    }
}

/// Commande d’une guirlande lumineuse sur Raspberry Pi.
#[pymodule]
fn sapin(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_class::<Guirlande>()?;
    module.add(
        "SequenceInterrompue",
        module.py().get_type::<SequenceInterrompue>(),
    )?;
    Ok(())
}
