# 1. Introduction
Chloria is a cute chloroplast. She doesn't perform regular "photosynthesis" but trains OCR models with synthetic photos.

## 2. Local development
Change to [`deployment-local`](./deployment-local/) directory:
```bash
cd ./deployment-local/
```

Start and get inside the container:
```bash
docker compose up --build --remove-orphans -d
docker compose exec chloria-backend bash
```

And follow each of the following documents to run the program:
- [`./chloria-backend/README.md`](./chloria-backend/README.md).
- [`./chloria-ai/README.md`](./chloria-ai/README.md).
