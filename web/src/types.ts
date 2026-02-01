export interface Movie {
    type: 'movie';
    title: string;
    file: string;
    poster: string;
}

export interface Folder {
    type: 'folder';
    name: string;
    children: (Movie | Folder)[];
}

export type FileNode = Movie | Folder;
