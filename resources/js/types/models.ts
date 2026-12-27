export type Quote = {
    id: number;
    book_id: number;
    body: string;
    page: number | null;
};

export type Book = {
    id: number;
    title: string;
    author: string;
    discussed_on: string;
    notes: string | null;
    quotes?: Quote[];
    quotes_count?: number;
};

export type Dictation = {
    id: number;
    book_id: number;
    status: 'pending' | 'done' | 'failed';
    text: string | null;
};
