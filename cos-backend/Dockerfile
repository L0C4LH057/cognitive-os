FROM python:3.11-slim

WORKDIR /app

# System dependencies for spaCy, pdfplumber, etc.
RUN apt-get update && apt-get install -y \
    gcc g++ build-essential \
    libpoppler-cpp-dev poppler-utils \
    libmagic1 curl \
    && rm -rf /var/lib/apt/lists/*

COPY requirements.txt .
RUN pip install --no-cache-dir -r requirements.txt
RUN python -m spacy download en_core_web_sm

COPY . .

EXPOSE 8000
CMD ["uvicorn", "app.main:app", "--host", "0.0.0.0", "--port", "8000"]
