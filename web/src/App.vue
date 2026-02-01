<script setup lang="ts">
import { ref, computed, onMounted } from 'vue';
import type { Movie, Folder, FileNode } from './types';

const rootItems = ref<FileNode[]>([]);
const currentMovie = ref<Movie | null>(null);
const loading = ref(true);
const breadcrumbs = ref<Folder[]>([]);

const currentItems = computed(() => {
    if (breadcrumbs.value.length === 0) {
        return rootItems.value;
    }
    const currentFolder = breadcrumbs.value[breadcrumbs.value.length - 1];
    return currentFolder.children;
});

const fetchMovies = async () => {
    try {
        const res = await fetch(`./movies.json?t=${Date.now()}`);
        if (!res.ok) throw new Error('Failed to load manifest');
        rootItems.value = await res.json();
    } catch (error) {
        console.error(error);
    } finally {
        loading.value = false;
    }
};

const handleItemClick = (item: FileNode) => {
    if (item.type === 'folder') {
        breadcrumbs.value.push(item);
    } else {
        play(item);
    }
};

const navigateTo = (index: number) => {
    if (index === -1) {
        breadcrumbs.value = [];
    } else {
        breadcrumbs.value = breadcrumbs.value.slice(0, index + 1);
    }
};

const play = (movie: Movie) => {
    currentMovie.value = movie;
};

const close = () => {
    currentMovie.value = null;
};

const onImgError = (e: Event) => {
    const img = e.target as HTMLImageElement;
    img.src = 'data:image/svg+xml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHdpZHRoPSIxMDAiIGhlaWdodD0iMTUwIiB2aWV3Qm94PSIwIDAgMTAwIDE1MCI+PHJlY3Qgd2lkdGg9IjEwMCUiIGhlaWdodD0iMTAwJSIgZmlsbD0iIzMzMyIvPjx0ZXh0IHg9IjUwJSIgeT0iNTAlIiBkeT0iLjNlbSIgZmlsbD0iIzY2NiIgZm9udC1zaXplPSIxMiIgdGV4dC1hbmNob3I9Im1pZGRsZSI+Tm8gQ292ZXI8L3RleHQ+PC9zdmc+';
};

const getAssetUrl = (path: string) => {
    if (path.startsWith('http')) return path;
    if (import.meta.env.DEV) {
        // In development, assume miniserve is on port 8080 on the same host
        return `http://${window.location.hostname}:8080/${path}`;
    }
    return path;
};

onMounted(() => {
    fetchMovies();
});
</script>

<template>
    <div class="container">
        <header>
            <h1 @click="navigateTo(-1)">🎬 LAN Cinema</h1>
            <nav class="breadcrumbs" v-if="!loading">
                <span class="crumb" :class="{ active: breadcrumbs.length === 0 }" @click="navigateTo(-1)">Home</span>
                <span v-for="(folder, index) in breadcrumbs" :key="index">
                    <span class="separator">/</span>
                    <span class="crumb" :class="{ active: index === breadcrumbs.length - 1 }" @click="navigateTo(index)">
                        {{ folder.name }}
                    </span>
                </span>
            </nav>
        </header>

        <div v-if="loading" class="loading">正在加载资源...</div>

        <div v-else class="grid">
            <div v-if="breadcrumbs.length > 0" class="card back-card" @click="breadcrumbs.pop()">
                <div class="folder-box">
                    <div class="folder-icon">↩</div>
                </div>
                <div class="title">返回上一级</div>
            </div>

            <div 
                v-for="(item, idx) in currentItems" 
                :key="idx" 
                class="card" 
                @click="handleItemClick(item)"
            >
                <div v-if="item.type === 'folder'" class="folder-box">
                    <div class="folder-icon">📁</div>
                </div>

                <div v-else class="poster-box">
                    <img :src="getAssetUrl(item.poster)" loading="lazy" @error="onImgError" />
                    <div class="play-icon">▶</div>
                </div>

                <div class="title">{{ item.type === 'folder' ? item.name : item.title }}</div>
            </div>
        </div>

        <div v-if="currentItems.length === 0 && !loading" class="empty-state">
            此文件夹为空
        </div>

        <div v-if="currentMovie" class="player-overlay" @click.self="close">
            <div class="player-box">
                <video controls autoplay :src="getAssetUrl(currentMovie.file)"></video>
                <button class="close-btn" @click="close">✕</button>
            </div>
        </div>
    </div>
</template>

<style scoped>
.container {
    max-width: 1200px;
    margin: 0 auto;
    padding: 15px;
}

header {
    margin-bottom: 20px;
}

h1 {
    margin: 0;
    font-size: 1.8rem;
    cursor: pointer;
}

.breadcrumbs {
    margin-top: 8px;
    font-size: 0.9rem;
    color: #888;
    overflow-x: auto;
    white-space: nowrap;
    padding-bottom: 5px;
}

.crumb {
    cursor: pointer;
}

.crumb.active {
    color: #ddd;
    font-weight: bold;
    cursor: default;
}

.separator {
    margin: 0 6px;
    color: #444;
}

.grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(110px, 1fr));
    gap: 15px;
}

@media (min-width: 600px) {
    .grid {
        grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
        gap: 20px;
    }
    h1 {
        font-size: 2.2rem;
    }
    .breadcrumbs {
        font-size: 1.1rem;
    }
}

.card {
    cursor: pointer;
    transition: transform 0.1s;
    display: flex;
    flex-direction: column;
}

.card:active {
    transform: scale(0.95);
}

.poster-box, .folder-box {
    position: relative;
    aspect-ratio: 2/3;
    background: #1e1e1e;
    border-radius: 8px;
    overflow: hidden;
    display: flex;
    align-items: center;
    justify-content: center;
    border: 1px solid #333;
}

.folder-icon {
    font-size: 2.5rem;
}

@media (min-width: 600px) {
    .folder-icon {
        font-size: 3.5rem;
    }
}

.poster-box img {
    width: 100%;
    height: 100%;
    object-fit: cover;
}

.play-icon {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    background: rgba(0, 0, 0, 0.2);
    font-size: 2.5rem;
    opacity: 0;
}

@media (hover: hover) {
    .card:hover {
        transform: scale(1.05);
    }
    .card:hover .play-icon {
        opacity: 1;
    }
}

.title {
    margin-top: 6px;
    font-size: 0.85rem;
    line-height: 1.2;
    max-height: 2.4em;
    overflow: hidden;
    text-overflow: ellipsis;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    -webkit-box-orient: vertical;
    text-align: center;
    color: #ccc;
}

.empty-state {
    text-align: center;
    padding: 100px 20px;
    color: #555;
}

.player-overlay {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.95);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 999;
}

.player-box {
    width: 100%;
    position: relative;
}

video {
    width: 100%;
    max-height: 100vh;
    outline: none;
}

.close-btn {
    position: absolute;
    top: -50px;
    right: 10px;
    background: none;
    border: none;
    color: white;
    font-size: 2.5rem;
    cursor: pointer;
    padding: 10px;
}

.loading {
    text-align: center;
    padding-top: 50px;
    color: #888;
}
</style>
