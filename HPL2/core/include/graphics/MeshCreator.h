/*
 * Copyright © 2009-2020 Frictional Games
 * 
 * This file is part of Amnesia: The Dark Descent.
 * 
 * Amnesia: The Dark Descent is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version. 

 * Amnesia: The Dark Descent is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 * 
 * You should have received a copy of the GNU General Public License
 * along with Amnesia: The Dark Descent.  If not, see <https://www.gnu.org/licenses/>.
 */

#ifndef HPL_MESHCREATOR_H
#define HPL_MESHCREATOR_H

#include "math/MathTypes.h"
#include "system/SystemTypes.h"
#include "system/LowLevelSystem.h"
#include "graphics/GraphicsTypes.h"
#include "graphics/LowLevelGraphics.h"
#include "graphics/Mesh.h"
#include "graphics/SubMesh.h"
#include "graphics/VertexBuffer.h"
#include "graphics/RustMesh.h"
#include "resources/Resources.h"
#include "resources/MaterialManager.h"
#include "resources/AnimationManager.h"

namespace hpl {

	class cMeshCreator
	{
	public:
		cMeshCreator(iLowLevelGraphics *apLowLevelGraphics, cResources *apResources)
			: mpLowLevelGraphics(apLowLevelGraphics), mpResources(apResources) {}

		iVertexBuffer* CreateWireframeVertexBuffer(iVertexBuffer *apSrc)
		{
			iVertexBuffer *pDest = apSrc->CreateCopy(eVertexBufferType_Hardware, eVertexBufferUsageType_Static, apSrc->GetVertexElementFlags());
			pDest->ResizeIndices(apSrc->GetIndexNum()*4);
			ohpl_meshgen_wireframe_into(apSrc->GetIndices(), (size_t)apSrc->GetIndexNum(), pDest->GetIndices());
			pDest->UpdateData(0, true);
			return pDest;
		}

		cMesh* CreateBox(const tString &asName, cVector3f avSize, const tString &asMaterial)
		{
			return MeshFrom(asName, CreateBoxVertexBuffer(avSize), asMaterial, false);
		}

		cMesh* CreatePlane(const tString &asName, const cVector3f& avCorner1, const cVector3f& avCorner2,
						   const cVector2f& avCorner1UV, const cVector2f& avCorner2UV, const cVector2f& avCorner3UV, const cVector2f& avCorner4UV,
						   const tString& asMaterial)
		{
			const cVector2f vUVs[4] = { avCorner1UV, avCorner2UV, avCorner3UV, avCorner4UV };
			OhplMeshData *pData = NULL;
			int lError = ohpl_meshgen_plane(&avCorner1, &avCorner2, vUVs, &pData);
			if(lError != 0)
			{
				Error("CreatePlane failed: plane corners are %s. Plane name: %s\n", lError == 1 ? "coincident" : "not coplanar", asName.c_str());
				return NULL;
			}
			iVertexBuffer *pVtx = Filled(mpLowLevelGraphics->CreateVertexBuffer(eVertexBufferType_Hardware, eVertexBufferDrawType_Tri, eVertexBufferUsageType_Dynamic, 4, 6), pData);
			pVtx->Compile(eVertexCompileFlag_CreateTangents);
			return MeshFrom(asName, pVtx, asMaterial, true);
		}

		cMesh* CreateSphere(const tString &asName, float afRadius, int alSections, int alSlices, const tString& asMaterial)
		{
			return MeshFrom(asName, Generated(ohpl_meshgen_sphere(afRadius, alSections, alSlices)), asMaterial, false);
		}

		cMesh* CreateCylinder(const tString &asName, const cVector2f &avSize, int alSections, const tString &asMaterial)
		{
			return MeshFrom(asName, Generated(ohpl_meshgen_cylinder(&avSize, alSections)), asMaterial, false);
		}

		cMesh* CreateCapsule(const tString &asName, const cVector2f &avSize, int alSections, int alSlices, const tString &asMaterial)
		{
			return MeshFrom(asName, Generated(ohpl_meshgen_capsule(&avSize, alSections, alSlices)), asMaterial, false);
		}

		cMesh* CreateCone(const tString &asName, const cVector2f &avSize, int alSections, const tString &asMaterial)
		{
			return MeshFrom(asName, Generated(ohpl_meshgen_cone(&avSize, alSections)), asMaterial, false);
		}

		iVertexBuffer* CreateSkyBoxVertexBuffer(float afSize)
		{
			iVertexBuffer *pSkyBox = mpLowLevelGraphics->CreateVertexBuffer(eVertexBufferType_Hardware, eVertexBufferDrawType_Quad, eVertexBufferUsageType_Static);
			pSkyBox->CreateElementArray(eVertexBufferElement_Color0, eVertexBufferElementFormat_Float, 4);
			pSkyBox->CreateElementArray(eVertexBufferElement_Texture0, eVertexBufferElementFormat_Float, 3);
			pSkyBox->CreateElementArray(eVertexBufferElement_Position, eVertexBufferElementFormat_Float, 4);
			FillFree(pSkyBox, ohpl_meshgen_sky_box(afSize), false);
			return Compiled(pSkyBox, 0);
		}

		iVertexBuffer* CreateBoxVertexBuffer(cVector3f avSize)
		{
			return Generated(ohpl_meshgen_box(&avSize));
		}

	private:
		static void FillFree(iVertexBuffer *apVtx, OhplMeshData *apData, bool abNormals)
		{
			const cColor col(1,1,1,1);
			for(uint32_t i=0; i<apData->vertexCount; ++i)
			{
				apVtx->AddVertexVec3f(eVertexBufferElement_Position, apData->positions[i]);
				if(abNormals) apVtx->AddVertexVec3f(eVertexBufferElement_Normal, apData->normals[i]);
				apVtx->AddVertexColor(eVertexBufferElement_Color0, col);
				apVtx->AddVertexVec3f(eVertexBufferElement_Texture0, apData->texcoords[i]);
			}
			for(uint32_t i=0; i<apData->indexCount; ++i) apVtx->AddIndex(apData->indices[i]);
			ohpl_meshgen_free(apData);
		}

		static iVertexBuffer* Compiled(iVertexBuffer *apVtx, tVertexCompileFlag aFlags)
		{
			if(apVtx->Compile(aFlags)) return apVtx;
			hplDelete(apVtx);
			return NULL;
		}

		static iVertexBuffer* Filled(iVertexBuffer *apVtx, OhplMeshData *apData)
		{
			apVtx->CreateElementArray(eVertexBufferElement_Position, eVertexBufferElementFormat_Float, 4);
			apVtx->CreateElementArray(eVertexBufferElement_Normal, eVertexBufferElementFormat_Float, 3);
			apVtx->CreateElementArray(eVertexBufferElement_Color0, eVertexBufferElementFormat_Float, 4);
			apVtx->CreateElementArray(eVertexBufferElement_Texture0, eVertexBufferElementFormat_Float, 3);
			FillFree(apVtx, apData, true);
			return apVtx;
		}

		iVertexBuffer* Generated(OhplMeshData *apData)
		{
			return Compiled(Filled(mpLowLevelGraphics->CreateVertexBuffer(eVertexBufferType_Hardware, eVertexBufferDrawType_Tri, eVertexBufferUsageType_Static), apData), eVertexCompileFlag_CreateTangents);
		}

		cMesh* MeshFrom(const tString &asName, iVertexBuffer *apVtx, const tString &asMaterial, bool abSetMaterialName)
		{
			cMesh *pMesh = hplNew(cMesh, (asName, _W(""), mpResources->GetMaterialManager(), mpResources->GetAnimationManager()));
			cSubMesh *pSubMesh = pMesh->CreateSubMesh("Main");
			pSubMesh->SetMaterial(mpResources->GetMaterialManager()->CreateMaterial(asMaterial));
			pSubMesh->SetVertexBuffer(apVtx);
			if(abSetMaterialName) pSubMesh->SetMaterialName(asMaterial);
			return pMesh;
		}

		iLowLevelGraphics *mpLowLevelGraphics;
		cResources *mpResources;
	};

};
#endif
