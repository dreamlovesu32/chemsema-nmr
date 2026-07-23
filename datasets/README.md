# Dataset policy

The repository tracks download manifests, parsers, licenses, and small
redistributable fixtures. Large public datasets belong in `datasets/cache/`,
which is ignored. Private spectra belong in `datasets/private/`, which is also
ignored.

Every accepted dataset must document:

- origin and version;
- license and redistribution status;
- nuclei and experimental conditions;
- whether assignments are atom-level, peak-level, or absent;
- known curation issues;
- its role in research or independent validation.
